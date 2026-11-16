//! Resource-admitted console reads; legacy store APIs are unchanged.
use ghost_core::{
    error::{Error, Result},
    ids::JobId,
    job::Job,
};
use std::{
    fs,
    io::Read,
    path::Path,
    sync::{Arc, OnceLock},
};
use tokio::sync::Semaphore;
const RECORD_BYTES: usize = 4 * 1024 * 1024;
// Shared across store instances and bounded read methods; overload never queues work.
static READ_ADMISSION: OnceLock<Arc<Semaphore>> = OnceLock::new();

pub(crate) async fn run<T, F>(operation: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T> + Send + 'static,
{
    let permit = READ_ADMISSION
        .get_or_init(|| Arc::new(Semaphore::new(1)))
        .clone()
        .try_acquire_owned()
        .map_err(|_| budget())?;
    tokio::task::spawn_blocking(move || {
        // Cancellation of the awaiting request must not release active read capacity.
        let _permit = permit;
        operation()
    })
    .await
    .map_err(|_| Error::Execution("bounded job reader interrupted".into()))?
}

fn budget() -> Error {
    Error::Configuration("console read budget exceeded".into())
}
fn regular(path: &Path) -> Result<fs::Metadata> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            Error::NotFound("job record missing".into())
        } else {
            Error::Io(error)
        }
    })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(Error::Execution(
            "console record is not an ordinary file".into(),
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(Error::Execution("console record is a reparse point".into()));
        }
    }
    Ok(metadata)
}
fn read(root: &Path, id: JobId, limit: usize) -> Result<(Job, usize)> {
    let path = root.join(format!("{id}.json"));
    let cap = limit.min(RECORD_BYTES);
    if regular(&path)?.len() > cap as u64 {
        return Err(budget());
    }
    let file = fs::File::open(&path)?;
    if file.metadata()?.len() > cap as u64 {
        return Err(budget());
    }
    let mut bytes = Vec::new();
    file.take(cap as u64 + 1).read_to_end(&mut bytes)?;
    if bytes.len() > cap {
        return Err(budget());
    }
    let job: Job = serde_json::from_slice(&bytes)?;
    if job.id != id {
        return Err(Error::Execution("job record identity mismatch".into()));
    }
    Ok((job, bytes.len()))
}
pub(crate) fn get(root: &Path, id: JobId, limit: usize) -> Result<Job> {
    read(root, id, limit).map(|(job, _)| job)
}
pub(crate) fn list(root: &Path, records: usize, bytes: usize) -> Result<Vec<Job>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(Error::Io(error)),
    };
    let mut ids = Vec::new();
    let mut expected = 0u64;
    // Admit metadata before parsing ANY record. Also bound unrelated/temp entries.
    for (index, entry) in entries.enumerate() {
        if index >= records.saturating_mul(4) {
            return Err(budget());
        }
        let entry = entry?;
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with('.') || !name.ends_with(".json") {
            continue;
        }
        let Ok(id) = name.trim_end_matches(".json").parse::<JobId>() else {
            continue;
        };
        if ids.len() >= records {
            return Err(budget());
        }
        let size = regular(&entry.path())?.len();
        if size > RECORD_BYTES as u64 {
            return Err(budget());
        }
        expected = expected.checked_add(size).ok_or_else(budget)?;
        if expected > bytes as u64 {
            return Err(budget());
        }
        ids.push(id);
    }
    let mut remaining = bytes;
    let mut jobs = Vec::with_capacity(ids.len());
    for id in ids {
        let (job, size) = read(root, id, remaining)?;
        remaining -= size;
        jobs.push(job);
    }
    Ok(jobs)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[tokio::test]
    async fn cancelled_request_cannot_release_admission_while_blocking_read_continues() {
        let (started_tx, started_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let caller = tokio::spawn(run(move || {
            let _ = started_tx.send(());
            release_rx
                .recv()
                .map_err(|_| Error::Execution("test reader released".into()))?;
            Ok(())
        }));
        started_rx.await.unwrap();
        caller.abort();
        let _ = caller.await;
        let overload = run(|| Ok(())).await;
        release_tx.send(()).unwrap();
        assert!(
            matches!(overload, Err(Error::Configuration(_))),
            "a cancelled HTTP future must not allow another blocking read"
        );
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            loop {
                if run(|| Ok(())).await.is_ok() {
                    break;
                }
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("actual work completion must release read admission");
    }
}
