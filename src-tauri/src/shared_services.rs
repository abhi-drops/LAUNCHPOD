use crate::platform::shell_command;

/// Runs `check_command` through the platform shell (`sh -c`, or PowerShell
/// on Windows); `true` iff it exits 0. Any spawn failure is treated as "not
/// running" rather than propagated, so a polling UI degrades gracefully
/// instead of throwing.
#[tauri::command]
pub fn check_service_status(check_command: String) -> bool {
    shell_command(&check_command)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[tauri::command]
pub fn run_service_action(command: String) -> Result<(), String> {
    let output = shell_command(&command)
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

    // Commands for "succeeds", "fails" and "fails with stderr output" in the
    // platform's own shell.
    const OK: &str = if cfg!(windows) { "exit 0" } else { "true" };
    const FAIL: &str = if cfg!(windows) { "exit 1" } else { "false" };
    const FAIL_WITH_STDERR: &str = if cfg!(windows) {
        "[Console]::Error.WriteLine('boom'); exit 1"
    } else {
        "echo boom >&2 && false"
    };

    #[test]
    fn check_service_status_reflects_real_exit_code() {
        assert!(check_service_status(OK.into()));
        assert!(!check_service_status(FAIL.into()));
        assert!(!check_service_status("this-command-does-not-exist-xyz".into()));
    }

    #[test]
    fn run_service_action_surfaces_stderr_on_failure() {
        assert!(run_service_action(OK.into()).is_ok());
        let err = run_service_action(FAIL_WITH_STDERR.into()).unwrap_err();
        assert_eq!(err, "boom");
    }
}
