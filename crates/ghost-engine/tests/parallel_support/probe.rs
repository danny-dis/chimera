use crate::workflow_support::git;
use async_trait::async_trait;
use ghost_core::{
    error::{Error, Result},
    worker::{WorkerRequest, WorkerResult},
};
use ghost_engine::slice::runner::SliceWorker;
use std::{
    path::PathBuf,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex,
    },
};
use tokio::sync::{Barrier, Notify, Semaphore};

#[derive(Clone, Debug)]
pub struct Observation {
    pub id: String,
    pub workspace: PathBuf,
    pub head: String,
    pub files: Vec<String>,
}

pub struct Probe {
    pub barrier: Option<Arc<Barrier>>,
    pub left_gate: Option<Arc<Semaphore>>,
    pub right_gate: Option<Arc<Semaphore>>,
    pub unowned_left: bool,
    pub unknown_left: bool,
    observations: Mutex<Vec<Observation>>,
    completed: Mutex<Vec<String>>,
    changed: Notify,
    active: AtomicUsize,
    peak: AtomicUsize,
}

impl Probe {
    pub fn serial() -> Arc<Self> {
        Arc::new(Self {
            barrier: None,
            left_gate: None,
            right_gate: None,
            unowned_left: false,
            unknown_left: false,
            observations: Mutex::new(Vec::new()),
            completed: Mutex::new(Vec::new()),
            changed: Notify::new(),
            active: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        })
    }

    pub fn gated() -> Arc<Self> {
        let mut probe = Self::serial();
        let p = Arc::get_mut(&mut probe).unwrap();
        p.barrier = Some(Arc::new(Barrier::new(3)));
        p.left_gate = Some(Arc::new(Semaphore::new(0)));
        p.right_gate = Some(Arc::new(Semaphore::new(0)));
        probe
    }

    pub fn observations(&self) -> Vec<Observation> {
        self.observations.lock().unwrap().clone()
    }

    pub fn count(&self) -> usize {
        self.observations.lock().unwrap().len()
    }

    pub fn peak(&self) -> usize {
        self.peak.load(Ordering::SeqCst)
    }

    pub fn completed(&self, id: &str) -> bool {
        self.completed.lock().unwrap().iter().any(|s| s == id)
    }

    pub async fn wait_completed(&self, id: &str) {
        loop {
            let changed = self.changed.notified();
            if self.completed(id) {
                return;
            }
            changed.await;
        }
    }

    pub fn release(&self) {
        self.left_gate.as_ref().unwrap().add_permits(1);
        self.right_gate.as_ref().unwrap().add_permits(1);
    }
}

struct Active<'a>(&'a AtomicUsize);
impl Drop for Active<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}

#[async_trait]
impl SliceWorker for Probe {
    async fn execute(&self, req: WorkerRequest) -> Result<WorkerResult> {
        let id = ["first", "left", "right", "extra", "join"]
            .into_iter()
            .find(|id| req.prompt.contains(&format!("Goal: Write {id}\n")))
            .expect("unexpected fixture prompt");
        let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
        let _active = Active(&self.active);
        self.peak.fetch_max(active, Ordering::SeqCst);
        let files = ["first", "left", "right", "extra", "join"]
            .into_iter()
            .filter(|id| req.workspace.join(format!("{id}.txt")).is_file())
            .map(String::from)
            .collect();
        self.observations.lock().unwrap().push(Observation {
            id: id.into(),
            head: git(&req.workspace, &["rev-parse", "HEAD"]),
            workspace: req.workspace.clone(),
            files,
        });
        self.changed.notify_one();
        if matches!(id, "left" | "right") {
            if let Some(barrier) = &self.barrier {
                barrier.wait().await;
            }
            let gate = if id == "left" {
                &self.left_gate
            } else {
                &self.right_gate
            };
            if let Some(gate) = gate {
                gate.acquire().await.unwrap().forget();
            }
        }
        tokio::task::yield_now().await;
        if id == "left" && self.unknown_left {
            return Err(Error::Execution(
                "injected uncertain worker transport".into(),
            ));
        }
        if id == "join" {
            for parent in ["left", "right"] {
                assert_eq!(
                    std::fs::read_to_string(req.workspace.join(format!("{parent}.txt")))?,
                    parent
                );
            }
        }
        std::fs::write(req.workspace.join(format!("{id}.txt")), id)?;
        if id == "left" && self.unowned_left {
            std::fs::write(req.workspace.join("unowned.txt"), "reject ownership")?;
        }
        self.completed.lock().unwrap().push(id.into());
        self.changed.notify_one();
        Ok(WorkerResult {
            exit_code: 0,
            final_message: None,
            event_log: req.workspace.join("no-events"),
            usage: Default::default(),
        })
    }
}
