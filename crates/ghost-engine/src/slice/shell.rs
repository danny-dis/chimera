// shell.rs — Process spawning that works on this Windows machine.
//
// Root cause discovered 2026-09-23: Rust's Command::new("bash") resolves to
// System32\bash.exe (WSL), which is broken here. Git-bash lives at
// C:\Program Files\Git\bin\bash.exe. `git` itself resolves correctly.
//
// Rules:
// - git commands: spawn `git` directly (no shell).
// - shell commands (test commands, compound git): spawn git-bash explicitly.

use ghost_core::error::{Error, Result};
use std::path::Path;
use std::time::Duration;
use tokio::process::Command;

use ghost_process as owned_process;

const GIT_TIMEOUT: Duration = Duration::from_secs(60);
const SHELL_TIMEOUT: Duration = Duration::from_secs(600);

// Bash normal exits are eight-bit. Native MSYS signal statuses can exceed that range.
pub(crate) fn normal_exit_code(status: &std::process::ExitStatus) -> Option<u8> {
    status.code().and_then(|code| u8::try_from(code).ok())
}

/// Path to git-bash (cached lookup).
fn git_bash() -> &'static str {
    static CANDIDATES: &[&str] = &[
        "C:\\Program Files\\Git\\bin\\bash.exe",
        "C:\\Program Files (x86)\\Git\\bin\\bash.exe",
    ];
    for c in CANDIDATES {
        if std::path::Path::new(c).exists() {
            return c;
        }
    }
    // Fall back to PATH (works on Linux/macOS and if git-bash is on PATH)
    "bash"
}

/// Canonicalize a path for Windows git.exe.
/// - Strips the \\?\ verbatim prefix (git.exe rejects it)
/// - Avoids MSYS-style /tmp paths (Windows git can't use them)
fn native(path: &Path) -> std::path::PathBuf {
    let p = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let s = p.to_string_lossy();
    if let Some(stripped) = s.strip_prefix(r"\\?\") {
        std::path::PathBuf::from(stripped.to_string())
    } else {
        p
    }
}

/// Run a git command directly (no shell), scoped with -C to a native path.
pub async fn git(cwd: &Path, args: &[&str]) -> Result<std::process::Output> {
    git_env(cwd, args, &[]).await
}

/// Run a git command with extra env vars.
pub async fn git_env(
    cwd: &Path,
    args: &[&str],
    envs: &[(&str, &str)],
) -> Result<std::process::Output> {
    let dir = native(cwd);
    let mut all = vec!["-C".to_string(), dir.to_string_lossy().to_string()];
    all.extend(args.iter().map(|s| s.to_string()));
    let refs: Vec<&str> = all.iter().map(|s| s.as_str()).collect();
    let mut cmd = Command::new("git");
    cmd.args(&refs);
    for (k, v) in envs {
        cmd.env(k, v);
    }
    owned_process::output(&mut cmd, GIT_TIMEOUT)
        .await
        .map_err(|e| Error::Execution(format!("git {:?} failed: {}", args, e)))
}

/// Run a shell command via git-bash (NOT WSL bash), cd'd into a native path.
pub async fn shell(cwd: &Path, command: &str) -> Result<std::process::Output> {
    shell_with_timeout(cwd, command, SHELL_TIMEOUT).await
}

/// Run a shell command with an owned subprocess and a caller-supplied deadline.
pub async fn shell_with_timeout(
    cwd: &Path,
    command: &str,
    deadline: Duration,
) -> Result<std::process::Output> {
    let dir = native(cwd);
    let dir_str = dir.to_string_lossy().replace('\'', "'\\''");
    let full = format!("cd '{}' && {}", dir_str, command);
    let mut cmd = Command::new(git_bash());
    cmd.arg("-c").arg(&full);
    owned_process::output(&mut cmd, deadline)
        .await
        .map_err(|e| Error::Execution(format!("shell {:?} failed: {}", command, e)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn git_direct_works() {
        let d = tempfile::tempdir().unwrap();
        let out = git(d.path(), &["init"]).await.unwrap();
        assert!(out.status.success());
        // The exact failing sequence from diff tests
        let out2 = git(d.path(), &["diff", "--cached"]).await.unwrap();
        assert!(
            out2.status.success(),
            "diff --cached failed: {} | native path was: {:?}",
            String::from_utf8_lossy(&out2.stderr),
            native(d.path())
        );
    }

    #[tokio::test]
    async fn shell_is_git_bash_not_wsl() {
        // WSL bash is broken on this machine; git-bash can echo.
        let d = tempfile::tempdir().unwrap();
        let out = shell(d.path(), "echo hello-from-real-bash").await.unwrap();
        assert!(out.status.success());
        assert!(String::from_utf8_lossy(&out.stdout).contains("hello-from-real-bash"));
    }
}
