mod workflow_support;

use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::{
    slice::runner::SliceWorker,
    workflow::{execute, review},
};
use std::sync::Arc;
use workflow_support::{git, Fixture, Writer};

struct GitlinkWriter(Arc<Writer>, String);

#[async_trait]
impl SliceWorker for GitlinkWriter {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let repo = req.workspace.clone();
        let result = self.0.execute(req).await?;
        git(
            &repo,
            &[
                "update-index",
                "--add",
                "--cacheinfo",
                &format!("160000,{},vendor", self.1),
            ],
        );
        Ok(result)
    }
}

#[tokio::test]
async fn review_patch_cannot_hide_gitlinks_with_repository_diff_configuration() {
    let f = Fixture::new();
    let original = git(&f.options.repo, &["rev-parse", "HEAD"]);
    git(
        &f.options.repo,
        &[
            "update-index",
            "--add",
            "--cacheinfo",
            &format!("160000,{original},vendor"),
        ],
    );
    git(
        &f.options.repo,
        &["commit", "-m", "existing gitlink baseline"],
    );
    std::fs::create_dir(f.options.repo.join("vendor")).unwrap();
    let target = git(&f.options.repo, &["rev-parse", "HEAD"]);
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["nodes"][0]["owns"] = serde_json::json!(["first.txt", "vendor"]);
        v["final_command"] = "test -f first.txt".into();
    });
    let worker = Arc::new(GitlinkWriter(Writer::new(), target));
    let plan = f.plan();
    let state = execute(&plan, &f.options, worker.clone()).await.unwrap();
    assert!(f.state().accepted);
    git(&f.options.repo, &["config", "diff.ignoreSubmodules", "all"]);
    git(&f.options.repo, &["config", "diff.submodule", "log"]);
    let packet = review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .unwrap();
    assert!(
        packet.changed_paths.contains(&"vendor".into()),
        "review hid an accepted gitlink change"
    );
    let copy = f.dir.path().join("apply-review");
    git(
        f.dir.path(),
        &[
            "clone",
            "--no-hardlinks",
            f.options.repo.to_str().unwrap(),
            copy.to_str().unwrap(),
        ],
    );
    let patch = f.dir.path().join("review.patch");
    std::fs::write(&patch, packet.patch_bytes).unwrap();
    git(
        &copy,
        &["apply", "--index", "--binary", patch.to_str().unwrap()],
    );
    assert_eq!(git(&copy, &["write-tree"]), packet.candidate_tree);
    assert_eq!(
        git(&f.options.repo, &["rev-parse", "HEAD"]),
        state.base_commit
    );
    assert_eq!(worker.0.count(), 1);
}
