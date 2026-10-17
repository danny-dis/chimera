mod checkers;
mod eligibility;
mod guards;
mod no_change;

use async_trait::async_trait;
use ghost_core::{
    error::{Error, Result},
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::slice::runner::SliceWorker;
use std::sync::{Arc, Mutex};

pub struct RepairWorker {
    pub requests: Mutex<Vec<WorkerRequest>>,
    pub succeeds_on: usize,
    pub unowned_on: Option<usize>,
    pub exit_code: i32,
    pub transport_error: bool,
}

impl RepairWorker {
    pub fn new(succeeds_on: usize, unowned_on: Option<usize>) -> Arc<Self> {
        Arc::new(Self {
            requests: Mutex::new(Vec::new()),
            succeeds_on,
            unowned_on,
            exit_code: 0,
            transport_error: false,
        })
    }

    pub fn count(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

#[async_trait]
impl SliceWorker for RepairWorker {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let attempt = {
            let mut requests = self.requests.lock().unwrap();
            requests.push(req.clone());
            requests.len()
        };
        let content = if attempt >= self.succeeds_on {
            "right\n".into()
        } else if attempt == 1 {
            "wrong\n".into()
        } else {
            format!("wrong-{attempt}\n")
        };
        std::fs::write(req.workspace.join("first.txt"), content)?;
        let unowned = req.workspace.join("unowned.txt");
        if unowned.exists() {
            std::fs::remove_file(&unowned)?;
        }
        if self.unowned_on == Some(attempt) {
            std::fs::write(unowned, "must not be hidden by another attempt\n")?;
        }
        if self.transport_error {
            return Err(Error::Execution("injected uncertain worker effects".into()));
        }
        Ok(WorkerResult {
            exit_code: self.exit_code,
            final_message: Some("scripted fixture, not model generation".into()),
            event_log: req.workspace.join("no-events"),
            usage: Default::default(),
        })
    }
}
