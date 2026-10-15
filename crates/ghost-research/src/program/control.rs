use crate::adapters::file_store::StoreError;
use std::time::{Duration, Instant};
pub(super) fn retry<T>(
    mut action: impl FnMut() -> Result<T, StoreError>,
    conflicts: bool,
) -> Result<T, StoreError> {
    let end = Instant::now() + Duration::from_secs(2);
    loop {
        match action() {
            Err(error)
                if Instant::now() < end
                    && (matches!(&error,StoreError::Io(e) if e.kind()==std::io::ErrorKind::WouldBlock)
                        || (conflicts && matches!(&error, StoreError::Conflict { .. }))) =>
            {
                std::thread::sleep(Duration::from_millis(2))
            }
            result => return result,
        }
    }
}
