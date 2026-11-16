//! Opt-in worker deadline and budget hints, not process or repair-loop ownership.
use crate::slice::runner::SliceWorker;
use async_trait::async_trait;
use ghost_core::{
    error::{Error, Result},
    worker::{WorkerRequest, WorkerResult},
};
use std::{sync::Arc, time::Duration};

/// Compose inside BudgetedWorker so timeout and cancellation consume a reservation.
/// Dropping the inner future delegates cleanup to its runtime adapter; it does not
/// establish that arbitrary worker processes stopped. Retry hints do not disable
/// SliceRunner repairs, and native request budgets do not encode model steps.
pub(super) struct LimitedWorker {
    inner: Arc<dyn SliceWorker>,
    deadline: Duration,
}

impl LimitedWorker {
    pub(super) fn new(inner: Arc<dyn SliceWorker>) -> Self {
        Self {
            inner,
            deadline: Duration::from_secs(240),
        }
    }
}

#[async_trait]
impl SliceWorker for LimitedWorker {
    async fn execute(&self, mut req: WorkerRequest) -> Result<WorkerResult> {
        req.budgets.wall_clock_secs = req.budgets.wall_clock_secs.min(240);
        req.budgets.stall_timeout_secs = req
            .budgets
            .stall_timeout_secs
            .min(req.budgets.wall_clock_secs);
        req.budgets.max_retries = 0;
        let deadline = self
            .deadline
            .min(Duration::from_secs(req.budgets.wall_clock_secs));
        match tokio::time::timeout(deadline, self.inner.execute(req)).await {
            Ok(result) => result,
            Err(_) => Err(Error::Execution(
                "known worker deadline exceeded; effects unknown".into(),
            )),
        }
    }
}

#[cfg(test)]
#[path = "limited_worker_tests.rs"]
mod tests;
