use super::*;

pub(super) fn run(
    scan: &scan::SourceScan,
    rebuild_paths: &[String],
    artifact_store: ArtifactStore,
    job_rx: &Mutex<mpsc::Receiver<usize>>,
    result_tx: mpsc::SyncSender<Completion>,
) -> Result<(), NativeError> {
    loop {
        let index = match job_rx
            .lock()
            .map_err(|_| NativeError::InvalidInput("parallel parser job lock was poisoned".into()))?
            .recv()
        {
            Ok(index) => index,
            Err(_) => break,
        };
        let result = (
            index,
            build_partition_for_path_with_workers(scan, &rebuild_paths[index], &artifact_store),
        );
        if result_tx.send(result).is_err() {
            break;
        }
    }
    Ok::<_, NativeError>(())
}
