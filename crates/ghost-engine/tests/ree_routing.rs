use ghost_engine::engine::{Engine,TaskExecutor,PlannedTask};
use ghost_core::{job::{Job,JobType,JobStatus},error::Result};
struct MustNotRun;
#[async_trait::async_trait]
impl TaskExecutor for MustNotRun {
 async fn run(&self,_:&Job,_:&PlannedTask)->Result<serde_json::Value>{panic!("static inspection reached builder executor")}
}
#[tokio::test]
async fn static_inspection_cannot_be_planned_or_executed_by_builder() {
 let engine=Engine::with_executor("test",Box::new(MustNotRun));
 let mut job=Job::new(JobType::InspectStatic,serde_json::json!({}));
 assert!(engine.plan(&job).unwrap_err().to_string().contains("REE dispatcher"));
 assert!(engine.execute(&mut job).await.unwrap_err().to_string().contains("REE dispatcher"));
 assert_eq!(job.status,JobStatus::Failed);assert!(job.result.is_none());
}
