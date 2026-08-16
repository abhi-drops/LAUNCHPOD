use std::process::Command;
use std::time::Duration;

struct CandidateProcess {
    pid: i32,
    command_line: String,
}

/// `ps -eo pid,command` filtered to processes whose *executable* (argv0's
/// basename, not the whole command line) is exactly "node" or "npm" — a
/// plain substring match on the full command line would also catch
/// unrelated processes with e.g. "node_modules" in a path argument.
fn list_node_processes() -> Vec<CandidateProcess> {
    let output = match Command::new("ps").args(["-eo", "pid,command"]).output() {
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

/// Resolves a process's current working directory via `lsof`, parsing the
/// `n`-prefixed line from `-Fn` field output. `None` if lsof can't resolve
/// it (e.g. a permissions edge case), not an error — callers fall back to
/// command-line matching in that case.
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

/// A process is "ours" iff its cwd is one of the known project paths (or a
/// subdirectory of one), or — as a defensive fallback when lsof can't
/// resolve cwd — one of those paths appears as a substring of its full
/// command line.
///
/// Project paths are canonicalized before comparing: macOS resolves `/tmp`
/// and `/var` to `/private/tmp` and `/private/var`, and `lsof` reports the
/// resolved form, so a naive string comparison against an unresolved path
/// (e.g. one built from `$TMPDIR`, or a symlinked project directory) would
/// silently never match.
fn matches_project(process: &CandidateProcess, project_paths: &[String]) -> bool {
    let canonical_paths: Vec<String> = project_paths
        .iter()
        .map(|p| {
            std::fs::canonicalize(p)
                .map(|c| c.to_string_lossy().to_string())
                .unwrap_or_else(|_| p.clone())
        })
        .collect();

    if let Some(cwd) = process_cwd(process.pid) {
        return canonical_paths
            .iter()
            .any(|p| cwd == *p || cwd.starts_with(&format!("{p}/")));
    }
    project_paths
        .iter()
        .any(|p| process.command_line.contains(p.as_str()))
}

fn is_alive(pid: i32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Kills node/npm processes running under one of `project_paths`, scoping
/// "clear" to projects LAUNCHPOD actually knows about instead of a blanket
/// `pkill node`. SIGTERM first, SIGKILL fallback after a short wait for
/// stragglers. Returns the count of processes actually signaled.
#[tauri::command]
pub fn clear_node_processes(project_paths: Vec<String>) -> Result<u32, String> {
    let mut killed = 0u32;

    for process in list_node_processes() {
        if !matches_project(&process, &project_paths) {
            continue;
        }

        let _ = Command::new("kill")
            .args(["-TERM", &process.pid.to_string()])
            .output();
        std::thread::sleep(Duration::from_millis(400));

        if is_alive(process.pid) {
            let _ = Command::new("kill")
                .args(["-KILL", &process.pid.to_string()])
                .output();
        }

        killed += 1;
    }

    Ok(killed)
}

#[cfg(test)]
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
    // `node` processes under two different temp-dir cwds (real `ps`/`lsof`
    // calls, no mocking), and asserts clear_node_processes selects exactly
    // the one matching the configured project path.
    //
    // NOTE on what this does NOT verify here: whether the SIGTERM/SIGKILL
    // this function issues actually reaches and terminates the target.
    // Direct experimentation in this coding sandbox found that a raw
    // parent->child `Child::kill()` (see KillOnDrop above) terminates
    // instantly, but a *spawned* `kill <pid>` subprocess signaling a
    // sibling process (exactly what clear_node_processes does, since the
    // real node/npm processes it targets are never children of the Tauri
    // process — they're launched via AppleScript into iTerm) reports
    // success but the target stays alive. This reproduces with a minimal
    // standalone binary outside cargo too, so it's a sandbox restriction
    // on cross-process signal delivery, not a bug in this test harness.
    // `kill -TERM`/`kill -KILL` via subprocess is standard, unrestricted
    // Unix behavior on a real (unsandboxed) Mac — this is the same class
    // of limitation as the missing Accessibility/screen-recording
    // permissions already documented in Dock_Luncher/NOTES.md. Actual
    // termination should be confirmed once by running the app for real
    // (spec's verification step 6) outside this sandbox.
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

        std::thread::sleep(Duration::from_millis(300)); // let lsof see real cwds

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
