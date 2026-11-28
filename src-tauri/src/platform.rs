use serde::Serialize;
use std::path::PathBuf;
use std::process::Command;

/// Marks a child process as "no console window" on Windows, where a GUI app
/// spawning `powershell`/`taskkill` would otherwise flash a console on every
/// call (the status poller does this every few seconds). No-op elsewhere.
pub fn hide_window(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// When running from an AppImage, the runtime points `LD_LIBRARY_PATH` and
/// friends at libraries bundled inside the image. Children (terminals, VS
/// Code) inherit that and can crash against the wrong libraries, so strip
/// those variables for anything we launch. No-op outside an AppImage.
pub fn clean_child_env(cmd: &mut Command) -> &mut Command {
    if std::env::var_os("APPIMAGE").is_some() {
        for var in [
            "LD_LIBRARY_PATH",
            "GTK_PATH",
            "GTK_EXE_PREFIX",
            "GTK_IM_MODULE_FILE",
            "GDK_PIXBUF_MODULE_FILE",
            "GIO_EXTRA_MODULES",
        ] {
            cmd.env_remove(var);
        }
    }
    cmd
}

/// Finds `name` on PATH (honouring PATHEXT on Windows). `None` if absent.
pub fn which(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    let exts: Vec<String> = if cfg!(windows) {
        std::env::var("PATHEXT")
            .unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".into())
            .split(';')
            .map(|e| e.to_string())
            .collect()
    } else {
        vec![String::new()]
    };

    for dir in std::env::split_paths(&path) {
        for ext in &exts {
            let candidate = dir.join(format!("{name}{ext}"));
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

/// Quotes `s` as a single POSIX shell word.
pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Quotes `s` as a single PowerShell string literal. PowerShell treats the
/// typographic single quotes as quote characters too, so they're doubled.
pub fn ps_quote(s: &str) -> String {
    let mut out = String::from("'");
    for c in s.chars() {
        out.push(c);
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
    }
    out.push('\'');
    out
}

/// Rewrites `a && b && c` as nested `$?` checks. PowerShell 5.1 (the one
/// built into Windows) has no `&&`; this behaves the same on 5.1 and 7+.
/// Splits naively on `&&`, the same way the UI's step editor does.
pub fn powershell_chain(command: &str) -> String {
    let steps: Vec<&str> = command
        .split("&&")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let mut iter = steps.iter().rev();
    let Some(last) = iter.next() else {
        return String::new();
    };
    let mut chained = (*last).to_string();
    for step in iter {
        chained = format!("{step}; if ($?) {{ {chained} }}");
    }
    chained
}

/// PowerShell 7 if installed, otherwise the Windows built-in.
pub fn powershell_exe() -> &'static str {
    if which("pwsh").is_some() {
        "pwsh"
    } else {
        "powershell"
    }
}

/// A `Command` that runs `script` through the OS's shell: `sh -c` on
/// macOS/Linux, PowerShell on Windows (with `&&` chains translated).
pub fn shell_command(script: &str) -> Command {
    #[cfg(windows)]
    {
        let mut cmd = Command::new(powershell_exe());
        cmd.args([
            "-NoProfile",
            "-NonInteractive",
            "-OutputFormat",
            "Text",
            "-Command",
        ])
        .arg(powershell_chain(script));
        hide_window(&mut cmd);
        cmd
    }
    #[cfg(not(windows))]
    {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(script);
        cmd
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlatformInfo {
    /// "macos" | "linux" | "windows"
    pub os: &'static str,
    /// Linux only: the terminal auto-detection would pick right now.
    pub detected_terminal: Option<String>,
    /// Linux only: terminals the settings override accepts by name.
    pub known_terminals: Vec<&'static str>,
}

#[tauri::command]
pub fn get_platform_info() -> PlatformInfo {
    PlatformInfo {
        os: std::env::consts::OS,
        detected_terminal: crate::launcher::detected_terminal(),
        known_terminals: crate::launcher::known_terminals(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sh_quote_escapes_single_quotes() {
        assert_eq!(sh_quote("plain"), "'plain'");
        assert_eq!(sh_quote("it's"), "'it'\\''s'");
    }

    #[test]
    fn ps_quote_doubles_quote_characters() {
        assert_eq!(ps_quote("plain"), "'plain'");
        assert_eq!(ps_quote("it's"), "'it''s'");
        assert_eq!(ps_quote("it\u{2019}s"), "'it\u{2019}\u{2019}s'");
    }

    #[test]
    fn powershell_chain_nests_steps() {
        assert_eq!(powershell_chain("npm i"), "npm i");
        assert_eq!(powershell_chain(""), "");
        assert_eq!(
            powershell_chain("git pull && npm i && npm run dev"),
            "git pull; if ($?) { npm i; if ($?) { npm run dev } }"
        );
    }

    #[cfg(unix)]
    #[test]
    fn which_finds_sh_and_misses_nonsense() {
        assert!(which("sh").is_some());
        assert!(which("launchpod-definitely-not-a-program").is_none());
    }
}
