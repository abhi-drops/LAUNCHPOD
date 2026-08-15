use serde::Deserialize;
use std::process::Command;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalService {
    pub name: String,
    pub path: String,
    pub command: String,
}

// iTerm2's default profile derives the tab title from the running job
// ("-zsh", "sleep", "npm", ...), which stomps on anything AppleScript's
// `set name` assigns. The LAUNCHPOD Launcher dynamic profile (see
// ensure_dynamic_profile) restricts the title to just the "Session Name"
// component instead, so setting it via this OSC escape sequence sticks.
fn shell_command_for(service: &TerminalService) -> String {
    let set_title = format!("printf '\\033]0;{}\\007'", service.name);
    let work = if service.command.trim().is_empty() {
        format!("cd '{}'", service.path)
    } else {
        format!("cd '{}' && {}", service.path, service.command)
    };
    format!("{set_title}; {work}")
}

const DYNAMIC_PROFILE_JSON: &str = r#"{
  "Profiles": [
    {
      "Name": "LAUNCHPOD Launcher",
      "Guid": "launchpod-tab-profile-7c3a91",
      "Dynamic Profile Parent Name": "Default",
      "Title Components": ["Session Name"]
    }
  ]
}
"#;

/// Writes (or refreshes) the "LAUNCHPOD Launcher" iTerm2 profile, a copy of
/// Default with a fixed tab title so our custom names aren't overwritten
/// by whatever job happens to be running. iTerm2 watches this folder and
/// picks up changes without a restart. Uses a distinct profile name/GUID/
/// filename from dock-launcher's "DOCK Launcher" profile so both apps can
/// coexist on the same machine.
fn ensure_dynamic_profile() -> Result<(), String> {
    let home = std::env::var("HOME").map_err(|e| e.to_string())?;
    let dir = std::path::Path::new(&home).join("Library/Application Support/iTerm2/DynamicProfiles");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    std::fs::write(dir.join("launchpod.json"), DYNAMIC_PROFILE_JSON).map_err(|e| e.to_string())
}

// AppleScript string literals are double-quoted, so backslashes and quotes
// inside the shell command we're embedding need escaping.
fn escape_for_applescript(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn run_osascript(script: &str) -> Result<(), String> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|e| format!("failed to launch osascript: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

/// Opens a single iTerm2 window with one tab per service, each `cd`'d into
/// its folder (and running the row's freeform command, if non-empty).
#[tauri::command]
pub fn open_in_iterm(services: Vec<TerminalService>) -> Result<(), String> {
    if services.is_empty() {
        return Ok(());
    }

    ensure_dynamic_profile()?;

    // iTerm2's scriptable application name is "iTerm", not "iTerm2".
    let mut script = String::from("tell application \"iTerm\"\nactivate\n");

    for (i, service) in services.iter().enumerate() {
        let cmd = escape_for_applescript(&shell_command_for(service));
        if i == 0 {
            script.push_str(&format!(
                "set newWindow to (create window with profile \"LAUNCHPOD Launcher\")\n\
                 tell current session of newWindow\n\
                 write text \"{cmd}\"\n\
                 end tell\n"
            ));
        } else {
            script.push_str(&format!(
                "tell newWindow\n\
                 create tab with profile \"LAUNCHPOD Launcher\"\n\
                 tell current session of current tab\n\
                 write text \"{cmd}\"\n\
                 end tell\n\
                 end tell\n"
            ));
        }
    }

    script.push_str("end tell\n");
    run_osascript(&script)
}

/// Opens a single folder as its own VS Code window. `-n` forces a fresh
/// process and `--new-window` tells VS Code not to fold the folder into
/// whatever window is already open (its default is to reuse it).
#[tauri::command]
pub fn open_in_vscode(path: String) -> Result<(), String> {
    let output = Command::new("open")
        .arg("-n")
        .arg("-a")
        .arg("Visual Studio Code")
        .arg("--args")
        .arg("--new-window")
        .arg(&path)
        .output()
        .map_err(|e| format!("failed to launch VS Code: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod checkpoint2_manual_verify {
    use super::*;

    // Temporary, run manually via `cargo test checkpoint2 -- --ignored --nocapture`
    // during checkpoint 2. Actually opens iTerm tabs / a VS Code window as a
    // side effect (real AppleScript / `open` calls) — not a hermetic unit
    // test, deleted once ProjectLaunchModal exercises this path for real.
    #[test]
    #[ignore]
    fn opens_iterm_tabs() {
        let result = open_in_iterm(vec![
            TerminalService {
                name: "dock-luncher-root".into(),
                path: "/Users/abhinand/Documents/Playground/Dock_Luncher".into(),
                command: "".into(),
            },
            TerminalService {
                name: "dock-launcher-app".into(),
                path: "/Users/abhinand/Documents/Playground/Dock_Luncher/dock-launcher".into(),
                command: "git status".into(),
            },
        ]);
        assert!(result.is_ok(), "open_in_iterm failed: {result:?}");
    }

    #[test]
    #[ignore]
    fn opens_vscode_window() {
        let result = open_in_vscode(
            "/Users/abhinand/Documents/Playground/Dock_Luncher/dock-launcher".into(),
        );
        assert!(result.is_ok(), "open_in_vscode failed: {result:?}");
    }
}
