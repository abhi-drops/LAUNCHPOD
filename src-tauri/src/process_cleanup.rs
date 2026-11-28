#[cfg(windows)]
use crate::platform::hide_window;
use std::process::Command;
#[cfg(unix)]
use std::time::Duration;

struct CandidateProcess {
    pid: i32,
    command_line: String,
}

/// `ps -eo pid,command` filtered to processes whose *executable* (argv0's
/// basename, not the whole command line) is exactly "node" or "npm" — a
/// plain substring match on the full command line would also catch
/// unrelated processes with e.g. "node_modules" in a path argument.
/// `-ww` stops `ps` truncating long command lines to the terminal width.
#[cfg(unix)]
fn list_node_processes() -> Vec<CandidateProcess> {
    let output = match Command::new("ps").args(["-ww", "-eo", "pid,command"]).output() {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .skip(1) // header row
        .filter_map(|line| {
            let line = line.trim_start();
            let (pid_str, command_line) = line.split_once(char::is_whitespace)?;
            let pid: i32 = pid_str.trim().parse().ok()?;
            let command_line = command_line.trim().to_string();
            let exe = command_line.split_whitespace().next().unwrap_or("");
            let basename = exe.rsplit('/').next().unwrap_or(exe);
            if basename == "node" || basename == "npm" {
                Some(CandidateProcess { pid, command_line })
            } else {
                None
            }
        })
        .collect()
}

/// Windows: every `node.exe`, with its command line, from the WMI process
/// table (`npm` there is a script run *by* node, so it shows up as node).
#[cfg(windows)]
fn list_node_processes() -> Vec<CandidateProcess> {
    let script = "Get-CimInstance Win32_Process -Filter \"Name='node.exe'\" | ForEach-Object { \"$($_.ProcessId)`t$($_.CommandLine)\" }";
    let output = match crate::platform::shell_command(script).output() {
        Ok(o) => o,
        Err(_) => return Vec::new(),
    };
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| {
            let (pid, command_line) = line.split_once('\t')?;
            Some(CandidateProcess {
                pid: pid.trim().parse().ok()?,
                command_line: command_line.trim().to_string(),
            })
        })
        .collect()
}

/// Resolves a process's current working directory, or `None` if it can't be
/// resolved (a permissions edge case; on Windows there's no cheap way at
/// all). Callers fall back to command-line matching in that case.
///
/// Linux reads the `/proc/<pid>/cwd` symlink; macOS parses the `n`-prefixed
/// line from `lsof -Fn` field output.
#[cfg(target_os = "linux")]
fn process_cwd(pid: i32) -> Option<String> {
    std::fs::read_link(format!("/proc/{pid}/cwd"))
        .ok()
        .map(|p| p.to_string_lossy().to_string())
}

#[cfg(target_os = "macos")]
fn process_cwd(pid: i32) -> Option<String> {
    let output = Command::new("lsof")
        .args(["-a", "-p", &pid.to_string(), "-d", "cwd", "-Fn"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    text.lines()
        .find_map(|line| line.strip_prefix('n').map(|s| s.to_string()))
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn process_cwd(_pid: i32) -> Option<String> {
    None
}

/// Whether `command_line` mentions the project folder `path`. Windows paths
/// are case-insensitive and may be written with either slash.
fn mentions_path(command_line: &str, path: &str) -> bool {
    if cfg!(windows) {
        let normalize = |s: &str| s.replace('/', "\\").to_lowercase();
        normalize(command_line).contains(&normalize(path))
    } else {
        command_line.contains(path)
    }
}

/// A process is "ours" iff its cwd is one of the known project paths (or a
/// subdirectory of one), or — as a defensive fallback when the cwd can't be
/// resolved — one of those paths appears as a substring of its full command
/// line. On Windows the fallback is the only check.
///
/// Project paths are canonicalized before comparing the cwd: macOS resolves
/// `/tmp` and `/var` to `/private/tmp` and `/private/var`, and the cwd is
/// reported in resolved form, so a naive string comparison against an
/// unresolved path (e.g. one built from `$TMPDIR`, or a symlinked project
/// directory) would silently never match.
fn matches_project(process: &CandidateProcess, project_paths: &[String]) -> bool {
    if let Some(cwd) = process_cwd(process.pid) {
        return project_paths.iter().any(|p| {
            let canonical = std::fs::canonicalize(p)
                .map(|c| c.to_string_lossy().to_string())
                .unwrap_or_else(|_| p.clone());
            cwd == canonical || cwd.starts_with(&format!("{canonical}/"))
        });
    }
    project_paths
        .iter()
        .any(|p| mentions_path(&process.command_line, p))
}

#[cfg(unix)]
fn is_alive(pid: i32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// SIGTERM first, SIGKILL fallback after a short wait for stragglers.
#[cfg(unix)]
fn terminate(pid: i32) {
    let _ = Command::new("kill")
        .args(["-TERM", &pid.to_string()])
        .output();
    std::thread::sleep(Duration::from_millis(400));

    if is_alive(pid) {
        let _ = Command::new("kill")
            .args(["-KILL", &pid.to_string()])
            .output();
    }
}

/// Windows has no SIGTERM for console programs, so go straight to a forced
/// kill of the process and everything it spawned (`/T`).
#[cfg(windows)]
fn terminate(pid: i32) {
    let mut cmd = Command::new("taskkill");
    cmd.args(["/PID", &pid.to_string(), "/T", "/F"]);
    hide_window(&mut cmd);
    let _ = cmd.output();
}

/// Kills node/npm processes running under one of `project_paths`, scoping
/// "clear" to projects LAUNCHPOD actually knows about instead of a blanket
/// `pkill node`. Returns the count of processes actually signaled.
#[tauri::command]
pub fn clear_node_processes(project_paths: Vec<String>) -> Result<u32, String> {
    let mut killed = 0u32;

    for process in list_node_processes() {
        if !matches_project(&process, &project_paths) {
            continue;
        }
        terminate(process.pid);
        killed += 1;
    }

    Ok(killed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_matching_respects_the_platform() {
        assert!(mentions_path("node /srv/app/server.js", "/srv/app"));
        assert!(!mentions_path("node /srv/other/server.js", "/srv/app"));
        if cfg!(windows) {
            assert!(mentions_path(r"node C:\Dev\App\server.js", "c:/dev/app"));
        } else {
            assert!(!mentions_path("node /srv/App/server.js", "/srv/app"));
        }
    }
}

#[cfg(all(test, unix))]
mod checkpoint9_manual_verify {
    use super::*;
    use std::process::{Child, Stdio};

    fn spawn_node_sleeper(cwd: &std::path::Path) -> Child {
        Command::new("node")
            .arg("-e")
            .arg("setInterval(() => {}, 1000)")
            .current_dir(cwd)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("failed to spawn node — is node installed and on PATH?")
    }

    /// Ensures spawned test processes are always reaped via a direct
    /// parent->child `Child::kill()` (a raw syscall, not a spawned `kill`
    /// subprocess), even if an assertion panics mid-test. Rust runs
    /// destructors during unwinding, so this Drop always fires.
    struct KillOnDrop(Vec<Child>);
    impl Drop for KillOnDrop {
        fn drop(&mut self) {
            for child in &mut self.0 {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }

    // Verifies the discovery/matching logic in isolation: spawns two REAL
    // `node` processes under two different temp-dir cwds (real `ps` and
    // lsof or /proc calls, no mocking), and asserts clear_node_processes
    // selects exactly the one matching the configured project path.
    //
    // NOTE on what this does NOT verify: whether the SIGTERM/SIGKILL this
    // function issues actually terminates the target. The real node/npm
    // processes it targets are never children of the Tauri process (they
    // run in a terminal the app opened), so it signals siblings through a
    // spawned `kill`. Some sandboxes block that cross-process delivery
    // while still reporting success, so actual termination should be
    // confirmed once by running the app for real.
    #[test]
    fn selects_exactly_the_matching_process() {
        let target_dir =
            std::env::temp_dir().join(format!("launchpod-test-target-{}", std::process::id()));
        let other_dir =
            std::env::temp_dir().join(format!("launchpod-test-other-{}", std::process::id()));
        std::fs::create_dir_all(&target_dir).unwrap();
        std::fs::create_dir_all(&other_dir).unwrap();

        let target_child = spawn_node_sleeper(&target_dir);
        let other_child = spawn_node_sleeper(&other_dir);
        let target_pid = target_child.id() as i32;
        let other_pid = other_child.id() as i32;
        let _guard = KillOnDrop(vec![target_child, other_child]);

        std::thread::sleep(Duration::from_millis(300)); // let the cwds settle

        let matched: Vec<i32> = list_node_processes()
            .into_iter()
            .filter(|c| matches_project(c, &[target_dir.to_string_lossy().to_string()]))
            .map(|c| c.pid)
            .collect();

        assert_eq!(
            matched,
            vec![target_pid],
            "should match exactly the target pid ({target_pid}), not the unrelated one ({other_pid})"
        );

        std::fs::remove_dir_all(&target_dir).ok();
        std::fs::remove_dir_all(&other_dir).ok();
    }
}
