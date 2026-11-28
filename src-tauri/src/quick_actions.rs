#[cfg(windows)]
use crate::platform::hide_window;
use crate::platform::shell_command;
use std::process::Command;

// ---------------------------------------------------------------------------
// macOS / Linux: find processes by exact name with `pgrep -x`, signal by pid.
// ---------------------------------------------------------------------------

/// `pgrep -x` compares against the kernel's process name, which Linux
/// truncates to 15 characters; a longer pattern silently matches nothing.
#[cfg(unix)]
fn comm_pattern(name: &str) -> String {
    name.chars().take(15).collect()
}

#[cfg(unix)]
fn pids_named(name: &str) -> Vec<i32> {
    Command::new("pgrep")
        .args(["-x", &comm_pattern(name)])
        .output()
        .map(|output| {
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .filter_map(|line| line.trim().parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// Our own ancestors (the shell or terminal that started LAUNCHPOD in dev
/// mode, say) must survive "Clear Terminal", or the app dies with them.
#[cfg(unix)]
fn ancestor_pids() -> Vec<i32> {
    let mut chain = Vec::new();
    let mut pid = std::process::id() as i32;
    while pid > 1 {
        chain.push(pid);
        // /proc/<pid>/stat is "pid (comm) state ppid ..."; comm may contain
        // spaces or parens, so split after the *last* ')'.
        let ppid = std::fs::read_to_string(format!("/proc/{pid}/stat"))
            .ok()
            .and_then(|stat| {
                let rest = &stat[stat.rfind(')')? + 1..];
                rest.split_whitespace().nth(1)?.parse::<i32>().ok()
            });
        match ppid {
            Some(parent) => pid = parent,
            None => break, // no /proc (macOS) or process gone
        }
    }
    chain
}

/// Counts processes named `name`, excluding our ancestors, so the UI can
/// report a friendly number ("Cleared 2 windows.").
#[cfg(unix)]
fn count_matching(name: &str) -> u32 {
    let protected = ancestor_pids();
    pids_named(name)
        .into_iter()
        .filter(|pid| !protected.contains(pid))
        .count() as u32
}

/// SIGTERMs every process named exactly `name` (except our ancestors).
/// Finding nothing is a normal "nothing to clear" outcome, not an error.
#[cfg(unix)]
fn terminate_named(name: &str) -> Result<(), String> {
    let protected = ancestor_pids();
    for pid in pids_named(name) {
        if protected.contains(&pid) {
            continue;
        }
        let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).output();
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Windows: PowerShell for counting, taskkill for killing.
// ---------------------------------------------------------------------------

#[cfg(windows)]
fn powershell_count(script: &str) -> u32 {
    shell_command(script)
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
        .unwrap_or(0)
}

/// Kills `image` (e.g. "WindowsTerminal.exe") and its children. taskkill
/// exits 128 when nothing matched — a normal "nothing to clear" outcome.
#[cfg(windows)]
fn taskkill_image(image: &str) -> Result<(), String> {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/IM", image, "/T", "/F"]);
    hide_window(&mut cmd);
    let output = cmd
        .output()
        .map_err(|e| format!("failed to run taskkill: {e}"))?;
    if output.status.success() || output.status.code() == Some(128) {
        return Ok(());
    }
    Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
}

// ---------------------------------------------------------------------------
// Commands
// ---------------------------------------------------------------------------

/// Quits the terminal LAUNCHPOD opens on this OS: iTerm2 on macOS, the
/// detected or configured terminal on Linux, Windows Terminal on Windows.
/// Blunt by design — it closes every window of that program, not just the
/// ones LAUNCHPOD launched (but never the one LAUNCHPOD itself was started
/// from).
#[tauri::command]
pub fn clear_terminal(app: tauri::AppHandle) -> Result<u32, String> {
    #[cfg(target_os = "macos")]
    {
        let _ = &app;
        let count = count_matching("iTerm2");
        terminate_named("iTerm2")?;
        Ok(count)
    }
    #[cfg(target_os = "linux")]
    {
        let override_ = crate::settings_store::terminal_override(&app);
        let name = crate::launcher::terminal_process_name(override_.as_deref())?;
        let count = count_matching(&name);
        terminate_named(&name)?;
        Ok(count)
    }
    #[cfg(target_os = "windows")]
    {
        let _ = &app;
        let count = powershell_count(
            "(Get-Process -Name WindowsTerminal -ErrorAction SilentlyContinue | Measure-Object).Count",
        );
        taskkill_image("WindowsTerminal.exe")?;
        Ok(count)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = &app;
        Err("not supported on this platform".into())
    }
}

/// Quits every VS Code window. Also sweeps the Electron helper processes:
/// they normally exit with the main process, but this covers stragglers
/// rather than trusting that in every case. The returned count is main
/// processes only, not helpers.
#[tauri::command]
pub fn clear_vscode() -> Result<u32, String> {
    #[cfg(target_os = "macos")]
    {
        let count = count_matching("Code");
        terminate_named("Code")?;
        let _ = Command::new("pkill").args(["-f", "Code Helper"]).output();
        Ok(count)
    }
    #[cfg(target_os = "linux")]
    {
        let mut count = 0;
        let protected = ancestor_pids();
        for name in ["code", "codium"] {
            for pid in pids_named(name) {
                if protected.contains(&pid) {
                    continue;
                }
                // helpers are the same binary with `--type=...`; count only
                // the main process per instance
                let is_helper = std::fs::read(format!("/proc/{pid}/cmdline"))
                    .map(|raw| String::from_utf8_lossy(&raw).contains("--type="))
                    .unwrap_or(false);
                if !is_helper {
                    count += 1;
                }
                let _ = Command::new("kill").args(["-TERM", &pid.to_string()]).output();
            }
        }
        Ok(count)
    }
    #[cfg(target_os = "windows")]
    {
        let count = powershell_count(
            "(Get-CimInstance Win32_Process -Filter \"Name='Code.exe'\" | Where-Object { $_.CommandLine -notmatch '--type=' } | Measure-Object).Count",
        );
        taskkill_image("Code.exe")?;
        Ok(count)
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        Err("not supported on this platform".into())
    }
}

/// Runs `redis-cli flushall` against the local default instance
/// (localhost:6379, no auth) — same platform-shell pattern as
/// shared_services.rs's run_service_action.
#[tauri::command]
pub fn flush_redis_cache() -> Result<(), String> {
    let output = shell_command("redis-cli flushall")
        .output()
        .map_err(|e| format!("failed to run redis-cli: {e}"))?;

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn comm_pattern_truncates_to_the_kernels_limit() {
        assert_eq!(comm_pattern("iTerm2"), "iTerm2");
        assert_eq!(comm_pattern("gnome-terminal-server"), "gnome-terminal-");
    }
}

#[cfg(all(test, unix))]
mod checkpoint_manual_verify {
    use super::*;
    use std::os::unix::fs::symlink;
    use std::process::{Child, Stdio};
    use std::time::Duration;

    // Spawns a harmless `sleep` process under a fake, unique name (via a
    // symlink) so count_matching/terminate_named can be exercised for real
    // without ever touching the user's actual terminal/VS Code processes.
    // Kept under 15 characters: Linux truncates process names to that.
    fn spawn_fake_app(name: &str) -> (Child, std::path::PathBuf) {
        let symlink_path = std::env::temp_dir().join(name);
        std::fs::remove_file(&symlink_path).ok();
        symlink(which_sleep(), &symlink_path).expect("symlink failed");
        let child = Command::new(&symlink_path)
            .arg("30")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn failed");
        (child, symlink_path)
    }

    fn which_sleep() -> std::path::PathBuf {
        crate::platform::which("sleep").expect("sleep not on PATH")
    }

    #[test]
    fn count_matching_finds_a_real_process_by_exact_name() {
        let name = format!("lp-fake-{}", std::process::id() % 100_000);
        assert!(name.len() <= 15);
        let (mut child, symlink_path) = spawn_fake_app(&name);
        std::thread::sleep(Duration::from_millis(200));

        assert_eq!(count_matching(&name), 1);
        assert_eq!(count_matching("launchpod-nope-xyz"), 0);

        let _ = child.kill();
        let _ = child.wait();
        std::fs::remove_file(&symlink_path).ok();
    }

    // NOTE: does not assert the process actually dies. In some sandboxes a
    // spawned `kill` can't signal a sibling process it didn't parent, so
    // what's verified here is that finding nothing is success, not an error.
    #[test]
    fn terminating_a_nonexistent_process_is_not_an_error() {
        assert!(terminate_named("launchpod-nope-xyz").is_ok());
    }

    #[test]
    fn our_own_ancestors_are_protected() {
        let ancestors = ancestor_pids();
        assert!(ancestors.contains(&(std::process::id() as i32)));
    }
}
