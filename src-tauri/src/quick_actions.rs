use std::process::Command;

/// Counts processes whose name exactly matches `name`, via `pgrep -x`. Used
/// purely to report a friendly count to the UI ("Cleared 2 windows.") —
/// the actual termination happens separately via `run_killall`.
fn count_matching(name: &str) -> u32 {
    Command::new("pgrep")
        .args(["-x", name])
        .output()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count() as u32
        })
        .unwrap_or(0)
}

/// Kills every process named exactly `name`. `killall` exits 1 when nothing
/// matches — that's a normal "nothing to clear" outcome, not an error.
fn run_killall(name: &str) -> Result<(), String> {
    let output = Command::new("killall")
        .arg(name)
        .output()
        .map_err(|e| format!("failed to run killall: {e}"))?;

    if output.status.success() || output.status.code() == Some(1) {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
}

/// Quits every iTerm2 window/process. Blunt by design — matches the
/// "Clear Node Processes" button's one-click-reset spirit, not scoped to
/// LAUNCHPOD-launched tabs specifically.
#[tauri::command]
pub fn clear_iterm2() -> Result<u32, String> {
    let count = count_matching("iTerm2");
    run_killall("iTerm2")?;
    Ok(count)
}

/// Quits every VS Code window. Also best-effort sweeps any "Code Helper"
/// subprocesses left behind — Electron's helper processes are children of
/// the main "Code" process and normally exit with it, but this covers
/// stragglers rather than trusting that in every case.
#[tauri::command]
pub fn clear_vscode() -> Result<u32, String> {
    let count = count_matching("Code");
    run_killall("Code")?;
    let _ = Command::new("pkill").args(["-f", "Code Helper"]).output();
    Ok(count)
}

/// Runs `redis-cli flushall` against the local default instance
/// (localhost:6379, no auth) — same plain `sh -c` pattern as
/// shared_services.rs's run_service_action.
#[tauri::command]
pub fn flush_redis_cache() -> Result<(), String> {
    let output = Command::new("sh")
        .arg("-c")
        .arg("redis-cli flushall")
        .output()
        .map_err(|e| format!("failed to run redis-cli: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod checkpoint_manual_verify {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::process::{Child, Stdio};
    use std::time::Duration;

    // Spawns a harmless `sleep` process under a fake, unique name (via a
    // symlink) so count_matching/run_killall can be exercised for real
    // without ever touching the user's actual iTerm2/VS Code processes.
    fn spawn_fake_app(name: &str) -> (Child, std::path::PathBuf) {
        let symlink_path = std::env::temp_dir().join(name);
        std::fs::remove_file(&symlink_path).ok();
        symlink("/bin/sleep", &symlink_path).expect("symlink failed");
        let child = Command::new(&symlink_path)
            .arg("30")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn failed");
        (child, symlink_path)
    }

    #[test]
    fn count_matching_finds_a_real_process_by_exact_name() {
        let name = format!("launchpod-test-fakeapp-{}", std::process::id());
        let (mut child, symlink_path) = spawn_fake_app(&name);
        std::thread::sleep(Duration::from_millis(200));

        assert_eq!(count_matching(&name), 1);
        assert_eq!(count_matching("launchpod-definitely-does-not-exist-xyz"), 0);

        let _ = child.kill();
        let _ = child.wait();
        std::fs::remove_file(&symlink_path).ok();
    }

    // NOTE: does not assert the process actually dies. As documented for
    // process_cleanup.rs, this coding sandbox restricts signal delivery
    // from a spawned subprocess (killall, here) to a sibling process it
    // didn't itself parent — a direct parent->child kill works instantly,
    // but killall-targeting-a-sibling reports success without the target
    // dying. That's a sandbox limitation, not a bug in run_killall, which
    // is standard, unrestricted behavior on a real Mac. What's verified
    // here is that a nonexistent name is handled as success (exit code 1),
    // not an error.
    #[test]
    fn killall_on_nonexistent_process_is_not_an_error() {
        let result = run_killall("launchpod-definitely-does-not-exist-xyz");
        assert!(result.is_ok(), "{result:?}");
    }
}
