#![allow(dead_code)]

use super::TerminalService;
use crate::platform::{clean_child_env, sh_quote, which};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    GnomeTerminal,
    CosmicTerm,
    Konsole,
    Xfce4Terminal,
    Kitty,
    Alacritty,
    Xterm,
    XTerminalEmulator,
}

/// Terminals LAUNCHPOD knows how to drive, in the fallback order used when
/// the desktop environment doesn't point at a specific one.
const TERMINALS: &[(&str, Kind)] = &[
    ("gnome-terminal", Kind::GnomeTerminal),
    ("cosmic-term", Kind::CosmicTerm),
    ("konsole", Kind::Konsole),
    ("xfce4-terminal", Kind::Xfce4Terminal),
    ("kitty", Kind::Kitty),
    ("alacritty", Kind::Alacritty),
    ("xterm", Kind::Xterm),
    ("x-terminal-emulator", Kind::XTerminalEmulator),
];

enum Terminal {
    Known(&'static str, Kind),
    /// A user-supplied command prefix (e.g. `foot -e`) that the shell
    /// invocation is appended to.
    Custom(Vec<String>),
}

pub fn known_terminals() -> Vec<&'static str> {
    TERMINALS.iter().map(|(name, _)| *name).collect()
}

fn known(name: &str) -> Option<(&'static str, Kind)> {
    TERMINALS.iter().find(|(n, _)| *n == name).copied()
}

/// The terminal that ships with the desktop environment, if recognised.
fn desktop_default(desktop: &str) -> Option<&'static str> {
    let desktop = desktop.to_ascii_uppercase();
    if desktop.contains("COSMIC") {
        Some("cosmic-term")
    } else if desktop.contains("KDE") {
        Some("konsole")
    } else if desktop.contains("XFCE") {
        Some("xfce4-terminal")
    } else if desktop.contains("GNOME") {
        Some("gnome-terminal")
    } else {
        None
    }
}

fn detection_order(desktop: &str) -> Vec<&'static str> {
    let mut order = Vec::new();
    if let Some(first) = desktop_default(desktop) {
        order.push(first);
    }
    for (name, _) in TERMINALS {
        if !order.contains(name) {
            order.push(*name);
        }
    }
    order
}

/// First installed terminal, preferring the desktop environment's own.
pub fn detect() -> Option<String> {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    detection_order(&desktop)
        .into_iter()
        .find(|name| which(name).is_some())
        .map(String::from)
}

fn resolve(terminal_override: Option<&str>) -> Result<Terminal, String> {
    let wanted = terminal_override
        .map(str::trim)
        .filter(|s| !s.is_empty());

    match wanted {
        None => {
            let name = detect().ok_or_else(|| {
                format!(
                    "No supported terminal found. Install one of: {}, or set a custom terminal in LAUNCHPOD's Terminal settings.",
                    known_terminals().join(", ")
                )
            })?;
            let (name, kind) = known(&name).expect("detect() only returns known terminals");
            Ok(Terminal::Known(name, kind))
        }
        Some(wanted) => match known(wanted) {
            Some((name, kind)) => {
                if which(name).is_none() {
                    return Err(format!(
                        "Terminal \"{name}\" (from LAUNCHPOD's Terminal settings) isn't installed or isn't on PATH."
                    ));
                }
                Ok(Terminal::Known(name, kind))
            }
            None => Ok(Terminal::Custom(
                wanted.split_whitespace().map(String::from).collect(),
            )),
        },
    }
}

/// The user's login shell. The service's command runs inside it
/// (interactively, so rc files load and tools like nvm are on PATH) and the
/// same shell is left running afterwards, like typing into a fresh terminal.
fn user_shell() -> String {
    std::env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/bash".into())
}

/// Sets the tab title via an OSC escape, `cd`s into the service's folder,
/// runs its command, then replaces itself with an interactive shell so the
/// terminal doesn't close when the command ends. Only uses syntax that
/// bash, zsh and fish all share.
fn shell_script(service: &TerminalService) -> String {
    let set_title = format!("printf '\\033]0;%s\\007' {}", sh_quote(&service.name));
    let work = if service.command.trim().is_empty() {
        format!("cd {}", sh_quote(&service.path))
    } else {
        format!("cd {} && {}", sh_quote(&service.path), service.command)
    };
    format!("{set_title}; {work}; exec \"$SHELL\" -i")
}

fn known_argv(
    program: &str,
    kind: Kind,
    index: usize,
    title: &str,
    inner: Vec<String>,
) -> Vec<String> {
    let mut argv = vec![program.to_string()];
    let flags: Vec<String> = match kind {
        // The first service opens a window, the rest join it as tabs.
        Kind::GnomeTerminal => vec![
            if index == 0 { "--window" } else { "--tab" }.into(),
            format!("--title={title}"),
            "--".into(),
        ],
        Kind::CosmicTerm => vec!["--".into()],
        Kind::Konsole => vec!["-e".into()],
        Kind::Xfce4Terminal => vec![format!("--title={title}"), "-x".into()],
        Kind::Kitty => vec!["--title".into(), title.into()],
        Kind::Alacritty => vec!["--title".into(), title.into(), "-e".into()],
        Kind::Xterm => vec!["-T".into(), title.into(), "-e".into()],
        Kind::XTerminalEmulator => vec!["-e".into()],
    };
    argv.extend(flags);
    argv.extend(inner);
    argv
}

/// One full command line (program first) per service.
fn invocations(terminal: &Terminal, services: &[TerminalService], shell: &str) -> Vec<Vec<String>> {
    services
        .iter()
        .enumerate()
        .map(|(index, service)| {
            let inner = vec![
                shell.to_string(),
                "-i".into(),
                "-c".into(),
                shell_script(service),
            ];
            match terminal {
                Terminal::Custom(prefix) => prefix.iter().cloned().chain(inner).collect(),
                Terminal::Known(program, kind) => {
                    known_argv(program, *kind, index, &service.name, inner)
                }
            }
        })
        .collect()
}

/// Starts one terminal process. Fails fast if it exits non-zero right away
/// (bad custom command, no display); otherwise it's left running and reaped
/// on a background thread when the user eventually closes it.
fn spawn(argv: &[String], shell: &str) -> Result<(), String> {
    let (program, args) = argv.split_first().ok_or("empty terminal command")?;
    let mut cmd = Command::new(program);
    cmd.args(args)
        .env("SHELL", shell)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    clean_child_env(&mut cmd);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("failed to launch {program}: {e}"))?;

    // gnome-terminal's client exits as soon as its server has the request,
    // and each later tab must come after the window exists, so give quick
    // exits a moment to show up before moving on.
    let deadline = Instant::now() + Duration::from_millis(300);
    loop {
        match child.try_wait() {
            Ok(Some(status)) if status.success() => return Ok(()),
            Ok(Some(status)) => return Err(format!("{program} exited with {status}")),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(25)),
            _ => break,
        }
    }
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

pub(super) fn open(
    services: &[TerminalService],
    terminal_override: Option<&str>,
) -> Result<(), String> {
    let terminal = resolve(terminal_override)?;
    let shell = user_shell();
    for argv in invocations(&terminal, services, &shell) {
        spawn(&argv, &shell)?;
    }
    Ok(())
}

/// Process name "Clear Terminal" should close for the resolved terminal.
pub fn process_name(terminal_override: Option<&str>) -> Result<String, String> {
    match resolve(terminal_override)? {
        Terminal::Known(_, Kind::GnomeTerminal) => Ok("gnome-terminal-server".into()),
        Terminal::Known(_, Kind::XTerminalEmulator) => Err(
            "\"x-terminal-emulator\" is an alias, so LAUNCHPOD can't tell which program to close. Pick a specific terminal in LAUNCHPOD's Terminal settings."
                .into(),
        ),
        Terminal::Known(name, _) => Ok(name.into()),
        Terminal::Custom(prefix) => {
            let program = &prefix[0];
            Ok(std::path::Path::new(program)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| program.clone()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn service(name: &str, path: &str, command: &str) -> TerminalService {
        TerminalService {
            name: name.into(),
            path: path.into(),
            command: command.into(),
        }
    }

    #[test]
    fn desktop_picks_its_own_terminal_first() {
        assert_eq!(detection_order("COSMIC")[0], "cosmic-term");
        assert_eq!(detection_order("pop:GNOME")[0], "gnome-terminal");
        assert_eq!(detection_order("KDE")[0], "konsole");
        assert_eq!(detection_order("")[0], "gnome-terminal");
        // every known terminal still appears exactly once
        let order = detection_order("COSMIC");
        assert_eq!(order.len(), TERMINALS.len());
    }

    #[test]
    fn script_quotes_paths_and_titles() {
        let script = shell_script(&service("it's api", "/home/me/my repo", "npm run dev"));
        assert_eq!(
            script,
            "printf '\\033]0;%s\\007' 'it'\\''s api'; cd '/home/me/my repo' && npm run dev; exec \"$SHELL\" -i"
        );
    }

    #[test]
    fn blank_command_only_changes_directory() {
        let script = shell_script(&service("web", "/srv/web", "  "));
        assert_eq!(
            script,
            "printf '\\033]0;%s\\007' 'web'; cd '/srv/web'; exec \"$SHELL\" -i"
        );
    }

    #[test]
    fn gnome_terminal_opens_a_window_then_tabs() {
        let terminal = Terminal::Known("gnome-terminal", Kind::GnomeTerminal);
        let services = [service("a", "/a", ""), service("b", "/b", "")];
        let runs = invocations(&terminal, &services, "/bin/zsh");
        assert_eq!(runs.len(), 2);
        assert_eq!(&runs[0][..4], ["gnome-terminal", "--window", "--title=a", "--"]);
        assert_eq!(&runs[1][..4], ["gnome-terminal", "--tab", "--title=b", "--"]);
        assert_eq!(&runs[0][4..7], ["/bin/zsh", "-i", "-c"]);
    }

    #[test]
    fn cosmic_term_gets_one_window_per_service() {
        let terminal = Terminal::Known("cosmic-term", Kind::CosmicTerm);
        let services = [service("a", "/a", ""), service("b", "/b", "")];
        let runs = invocations(&terminal, &services, "/bin/bash");
        assert_eq!(&runs[0][..2], ["cosmic-term", "--"]);
        assert_eq!(&runs[1][..2], ["cosmic-term", "--"]);
    }

    #[test]
    fn custom_prefix_is_used_verbatim() {
        let terminal = Terminal::Custom(vec!["foot".into(), "-e".into()]);
        let runs = invocations(&terminal, &[service("a", "/a", "ls")], "/bin/bash");
        assert_eq!(&runs[0][..4], ["foot", "-e", "/bin/bash", "-i"]);
    }

    // Opens real terminal windows, so it's ignored by default. Run with
    // `cargo test opens_real_terminal_windows -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn opens_real_terminal_windows() {
        let result = open(
            &[
                service("launchpod-manual-a", "/tmp", "echo launchpod-manual-ok"),
                service("launchpod-manual-b", "/usr", ""),
            ],
            None,
        );
        assert!(result.is_ok(), "open failed: {result:?}");
    }

    #[test]
    fn process_names_match_the_resolved_terminal() {
        // `process_name` goes through `resolve`, which needs the terminal
        // installed; a custom prefix never does.
        assert_eq!(
            process_name(Some("/opt/foot/bin/foot -e")).unwrap(),
            "foot"
        );
    }
}
