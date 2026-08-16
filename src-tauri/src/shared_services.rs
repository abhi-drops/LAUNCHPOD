use std::process::Command;

/// Runs `check_command` via `sh -c`; `true` iff it exits 0. Any spawn
/// failure is treated as "not running" rather than propagated, so a
/// polling UI degrades gracefully instead of throwing.
#[tauri::command]
pub fn check_service_status(check_command: String) -> bool {
    Command::new("sh")
        .arg("-c")
        .arg(&check_command)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[tauri::command]
pub fn run_service_action(command: String) -> Result<(), String> {
    let output = Command::new("sh")
        .arg("-c")
        .arg(&command)
        .output()
        .map_err(|e| format!("failed to run command: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod checkpoint8_manual_verify {
    use super::*;

    #[test]
    fn check_service_status_reflects_real_exit_code() {
        assert!(check_service_status("true".into()));
        assert!(!check_service_status("false".into()));
        assert!(!check_service_status("this-command-does-not-exist-xyz".into()));
    }

    #[test]
    fn run_service_action_surfaces_stderr_on_failure() {
        assert!(run_service_action("true".into()).is_ok());
        let err = run_service_action("echo boom >&2 && false".into()).unwrap_err();
        assert_eq!(err, "boom");
    }
}
