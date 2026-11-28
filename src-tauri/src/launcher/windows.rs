#![allow(dead_code)]

use super::TerminalService;
use crate::platform::{powershell_chain, powershell_exe, ps_quote};
use std::process::Command;

/// PowerShell script for one service: set the window title, `cd` into the
/// folder (aborting the script if that fails), then run the row's command.
fn powershell_script(service: &TerminalService) -> String {
    let mut script = format!(
        "$Host.UI.RawUI.WindowTitle = {}; Set-Location -LiteralPath {} -ErrorAction Stop",
        ps_quote(&service.name),
        ps_quote(&service.path),
    );
    let work = powershell_chain(&service.command);
    if !work.is_empty() {
        script.push_str("; ");
        script.push_str(&work);
    }
    script
}

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (chunk[0] as u32) << 16
            | (*chunk.get(1).unwrap_or(&0) as u32) << 8
            | *chunk.get(2).unwrap_or(&0) as u32;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TABLE[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TABLE[n as usize & 63] as char } else { '=' });
    }
    out
}

/// `-EncodedCommand` takes base64 of the UTF-16LE script. Passing the script
/// this way sidesteps every quoting layer between us and PowerShell —
/// including Windows Terminal, which treats `;` in its own command line as a
/// subcommand separator.
fn encode_command(script: &str) -> String {
    let utf16le: Vec<u8> = script.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
    base64(&utf16le)
}

fn shell_argv(shell: &str, service: &TerminalService) -> Vec<String> {
    vec![
        shell.into(),
        "-NoExit".into(),
        "-EncodedCommand".into(),
        encode_command(&powershell_script(service)),
    ]
}

/// One `wt` command line: a new window, one tab per service.
fn windows_terminal_args(shell: &str, services: &[TerminalService]) -> Vec<String> {
    let mut args: Vec<String> = vec!["-w".into(), "new".into()];
    for (i, service) in services.iter().enumerate() {
        if i > 0 {
            args.push(";".into());
        }
        args.extend([
            "new-tab".into(),
            "--title".into(),
            service.name.clone(),
            // keep our title instead of PowerShell's own
            "--suppressApplicationTitle".into(),
            "--".into(),
        ]);
        args.extend(shell_argv(shell, service));
    }
    args
}

/// A fresh console window even when we were launched from one (dev mode).
fn new_console(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NEW_CONSOLE: u32 = 0x0000_0010;
        cmd.creation_flags(CREATE_NEW_CONSOLE);
    }
    cmd
}

pub(super) fn open(services: &[TerminalService]) -> Result<(), String> {
    let shell = powershell_exe();

    // Windows Terminal is the happy path. `wt.exe` is an app-execution alias
    // that's awkward to probe for, so just try it and fall back on NotFound.
    match Command::new("wt")
        .args(windows_terminal_args(shell, services))
        .spawn()
    {
        Ok(mut child) => {
            std::thread::spawn(move || {
                let _ = child.wait();
            });
            return Ok(());
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("failed to launch Windows Terminal: {e}")),
    }

    // No Windows Terminal: one PowerShell console window per service.
    for service in services {
        let mut argv = shell_argv(shell, service).into_iter();
        let program = argv.next().expect("shell_argv always has a program");
        let mut cmd = Command::new(program);
        cmd.args(argv);
        new_console(&mut cmd);
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("failed to launch PowerShell: {e}"))?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
    }
    Ok(())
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
    fn base64_matches_the_rfc_vectors() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foo"), "Zm9v");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
    }

    #[test]
    fn encoded_command_is_utf16le_base64() {
        // "A" -> 41 00 -> "QQA="
        assert_eq!(encode_command("A"), "QQA=");
    }

    #[test]
    fn script_sets_title_changes_directory_and_chains_commands() {
        let script = powershell_script(&service(
            "api",
            r"C:\Users\me\my repo",
            "git pull && npm run dev",
        ));
        assert_eq!(
            script,
            "$Host.UI.RawUI.WindowTitle = 'api'; Set-Location -LiteralPath 'C:\\Users\\me\\my repo' -ErrorAction Stop; git pull; if ($?) { npm run dev }"
        );
    }

    #[test]
    fn blank_command_only_changes_directory() {
        let script = powershell_script(&service("web", r"C:\web", ""));
        assert!(script.ends_with("-ErrorAction Stop"), "{script}");
    }

    #[test]
    fn windows_terminal_gets_one_tab_per_service() {
        let services = [service("a", r"C:\a", ""), service("b", r"C:\b", "")];
        let args = windows_terminal_args("pwsh", &services);
        assert_eq!(&args[..3], ["-w", "new", "new-tab"]);
        assert_eq!(args.iter().filter(|a| *a == "new-tab").count(), 2);
        assert_eq!(args.iter().filter(|a| *a == ";").count(), 1);
        // the encoded script never contains characters wt would split on
        assert!(args
            .iter()
            .filter(|a| a.as_str() != ";")
            .all(|a| !a.contains(';')));
    }
}
