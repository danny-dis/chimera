mod workflow_support;

use async_trait::async_trait;
use ghost_core::{
    error::Result,
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::{
    slice::runner::SliceWorker,
    workflow::{execute_with_limit, review},
};
use std::sync::Arc;
use workflow_support::{git, Fixture, Writer};

struct BinaryWriter(Arc<Writer>);

#[async_trait]
impl SliceWorker for BinaryWriter {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let path = req.workspace.join("first.txt");
        let result = self.0.execute(req).await?;
        std::fs::write(path, [0, 255, 1, 254, 0, 99])?;
        Ok(result)
    }
}

#[tokio::test]
async fn binary_review_patch_reconstructs_the_exact_parallel_candidate_tree() {
    let f = Fixture::new();
    f.edit(|v| {
        v["nodes"].as_array_mut().unwrap().truncate(1);
        v["repair"] = serde_json::json!({"max_repairs": 0});
        v["final_command"] = "test -f first.txt".into();
    });
    let plan = f.plan();
    let worker = Arc::new(BinaryWriter(Writer::new()));
    let state = execute_with_limit(&plan, &f.options, worker.clone(), 2)
        .await
        .unwrap();
    assert!(f.state().accepted);
    let packet = review(&plan, &f.options.repo, &f.options.state_dir)
        .await
        .unwrap();
    assert!(String::from_utf8_lossy(&packet.patch_bytes).contains("GIT binary patch"));
    let copy = f.dir.path().join("independent-copy");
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
    std::fs::write(&patch, &packet.patch_bytes).unwrap();
    git(
        &copy,
        &["apply", "--index", "--binary", patch.to_str().unwrap()],
    );
    assert_eq!(git(&copy, &["write-tree"]), packet.candidate_tree);
    assert_eq!(
        std::fs::read(copy.join("first.txt")).unwrap(),
        [0, 255, 1, 254, 0, 99]
    );
    assert_eq!(
        git(&f.options.repo, &["rev-parse", "HEAD"]),
        state.base_commit
    );
    assert_eq!(worker.0.count(), 1);
}
