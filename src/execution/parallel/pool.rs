use super::*;

pub(super) fn run(
    plan: Plan<'_>,
    worker_count: usize,
    mut consume: impl FnMut(usize, PartitionBuildResult) -> Result<(), NativeError>,
) -> Result<ExecutionPlanStats, NativeError> {
    let mut slots = window::reserve(worker_count)?;
    let (job_tx, job_rx) = mpsc::sync_channel(worker_count);
    let (result_tx, result_rx) = mpsc::sync_channel(worker_count);
    let job_rx = Mutex::new(job_rx);
    thread::scope(|scope| {
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            let store = plan.store.clone();
            let rx = &job_rx;
            let tx = result_tx.clone();
            handles.push(scope.spawn(move || worker::run(plan.scan, plan.paths, store, rx, tx)));
        }
        drop(result_tx);
        let stats = ordered::drain(&plan, &mut slots, job_tx, &result_rx, &mut consume)?;
        join(handles)?;
        Ok(stats)
    })
}
fn join(
    handles: Vec<thread::ScopedJoinHandle<'_, Result<(), NativeError>>>,
) -> Result<(), NativeError> {
    for handle in handles {
        handle
            .join()
            .map_err(|_| NativeError::InvalidInput("parallel parser panicked".to_string()))??;
    }
    Ok::<_, NativeError>(())
}
