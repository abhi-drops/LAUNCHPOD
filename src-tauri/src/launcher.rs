use serde::Deserialize;
use std::process::{Command, Stdio};

// All three backends are compiled on every OS (only one is *called*), so the
// pure parts — argv building, quoting, encoding — are unit-testable anywhere
// and a Linux `cargo check` also type-checks the Windows and macOS code.
mod linux;
mod macos;
mod windows;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalService {
    pub name: String,
    pub path: String,
    pub command: String,
}

/// Linux only: the terminal auto-detection would currently pick.
pub fn detected_terminal() -> Option<String> {
    if cfg!(target_os = "linux") {
        linux::detect()
    } else {
        None
    }
}

/// Linux only: terminal names the settings override accepts.
pub fn known_terminals() -> Vec<&'static str> {
    if cfg!(target_os = "linux") {
        linux::known_terminals()
    } else {
        Vec::new()
    }
}

/// Linux only: the process name "Clear Terminal" should close.
#[cfg(target_os = "linux")]
pub fn terminal_process_name(terminal_override: Option<&str>) -> Result<String, String> {
    linux::process_name(terminal_override)
}

/// Opens the services in the platform's terminal: iTerm2 tabs on macOS,
/// Windows Terminal tabs (or PowerShell windows) on Windows, and the
/// detected or configured terminal on Linux. Each service is `cd`'d into its
/// folder and runs the row's freeform command, if non-empty.
#[tauri::command]
pub fn open_in_terminal(
    app: tauri::AppHandle,
    services: Vec<TerminalService>,
) -> Result<(), String> {
    if services.is_empty() {
        return Ok(());
    }
    let terminal = crate::settings_store::terminal_override(&app);
    open_terminals(&services, terminal.as_deref())
}

#[cfg(target_os = "macos")]
fn open_terminals(services: &[TerminalService], _terminal: Option<&str>) -> Result<(), String> {
    macos::open(services)
}

#[cfg(target_os = "linux")]
fn open_terminals(services: &[TerminalService], terminal: Option<&str>) -> Result<(), String> {
    linux::open(services, terminal)
}

#[cfg(target_os = "windows")]
fn open_terminals(services: &[TerminalService], _terminal: Option<&str>) -> Result<(), String> {
    windows::open(services)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
fn open_terminals(_services: &[TerminalService], _terminal: Option<&str>) -> Result<(), String> {
    Err("opening a terminal isn't supported on this platform".into())
}

/// Opens a single folder as its own VS Code window.
#[tauri::command]
pub fn open_in_vscode(path: String) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        macos::open_vscode(&path)
    }
    #[cfg(not(target_os = "macos"))]
    {
        open_vscode_cli(&path)
    }
}

/// Linux/Windows: VS Code's `code` CLI (a `.cmd` shim on Windows, which
/// `which` finds via PATHEXT). `--new-window` stops it folding the folder
/// into an already-open window. stdio is nulled because `code` can spawn the
/// editor as a long-lived child that would otherwise hold our pipes open.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn open_vscode_cli(path: &str) -> Result<(), String> {
    let exe = ["code", "codium"]
        .iter()
        .find_map(|name| crate::platform::which(name))
        .ok_or("VS Code's `code` command wasn't found on PATH. Install VS Code, or on Windows re-run its installer with \"Add to PATH\" ticked.")?;

    let mut cmd = Command::new(&exe);
    cmd.arg("--new-window")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    crate::platform::hide_window(&mut cmd);
    crate::platform::clean_child_env(&mut cmd);

    let status = cmd
        .status()
        .map_err(|e| format!("failed to launch VS Code: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("VS Code exited with {status}"))
    }
}
