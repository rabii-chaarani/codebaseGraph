use super::*;
pub(super) fn start(
    job_tx: &mpsc::SyncSender<usize>,
    count: usize,
    worker_count: usize,
) -> Result<std::ops::Range<usize>, NativeError> {
    let mut remaining = 0..count;
    for index in remaining.by_ref().take(worker_count) {
        window::send(job_tx, index)?;
    }
    Ok(remaining)
}
