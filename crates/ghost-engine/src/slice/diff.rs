// diff.rs - Factory-captured diff (Windows/autocrlf-robust)
//
// Design rule: the factory computes the diff itself, never trusting agent prose.
// Staging must succeed before its index is used as evidence. Line-ending
// warnings never justify accepting stale content after a failed git add.

use crate::slice::shell;
use ghost_core::error::Result;
use std::path::Path;
use tracing::debug;

#[derive(Debug, Clone)]
pub struct CapturedDiff {
    pub patch: String,
    pub files_changed: usize,
}

pub async fn capture(workspace: &Path) -> Result<CapturedDiff> {
    // Never reuse a stale index when staging fails.
    let add = shell::git(workspace, &["add", "-A"]).await?;
    if !add.status.success() {
        return Err(ghost_core::error::Error::Repository(format!(
            "git add failed: {}",
            String::from_utf8_lossy(&add.stderr)
        )));
    }
    let diff_output = shell::git(workspace, &["diff", "--cached"]).await?;

    if !diff_output.status.success() {
        let stderr = String::from_utf8_lossy(&diff_output.stderr);
        return Err(ghost_core::error::Error::Execution(format!(
            "git diff failed: {}",
            stderr
        )));
    }

    let patch = String::from_utf8_lossy(&diff_output.stdout).to_string();
    let files_changed = patch.matches("diff --git").count();
    debug!(files_changed, bytes = patch.len(), "captured diff");
    Ok(CapturedDiff {
        patch,
        files_changed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use tempfile::tempdir;

    fn init_git_repo(dir: &Path) {
        // NOTE: never use `bash` here — Windows resolves it to broken WSL bash.
        let run = |args: &[&str]| {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(dir)
                .output()
                .expect("spawn git");
            assert!(
                out.status.success(),
                "git {:?} failed: {}",
                args,
                String::from_utf8_lossy(&out.stderr)
            );
        };
        run(&["init"]);
        run(&["config", "user.email", "t@t.com"]);
        run(&["config", "user.name", "t"]);
        std::fs::write(dir.join("README.md"), "# t\n").unwrap();
        run(&["add", "-A"]);
        run(&["commit", "-qm", "init"]);
    }

    #[tokio::test]
    async fn diff_capture_single_file() {
        let d = tempdir().unwrap();
        init_git_repo(d.path());
        std::fs::write(d.path().join("a.txt"), "A\n").unwrap();
        let diff = capture(d.path()).await.unwrap();
        assert_eq!(diff.files_changed, 1);
        assert!(diff.patch.contains("a.txt"));
    }

    #[tokio::test]
    async fn diff_capture_multiple_files() {
        let d = tempdir().unwrap();
        init_git_repo(d.path());
        std::fs::write(d.path().join("a.txt"), "A\n").unwrap();
        std::fs::write(d.path().join("b.txt"), "B\n").unwrap();
        let diff = capture(d.path()).await.unwrap();
        assert_eq!(diff.files_changed, 2);
    }

    #[tokio::test]
    async fn diff_capture_no_changes() {
        let d = tempdir().unwrap();
        init_git_repo(d.path());
        let diff = capture(d.path()).await.unwrap();
        assert_eq!(diff.files_changed, 0);
        assert!(diff.patch.is_empty());
    }
}
