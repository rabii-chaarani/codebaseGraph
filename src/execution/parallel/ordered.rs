use super::*;

pub(super) fn drain(
    plan: &Plan<'_>,
    result_slots: &mut [Option<Build>],
    job_tx: mpsc::SyncSender<usize>,
    result_rx: &mpsc::Receiver<Completion>,
    consume: &mut impl FnMut(usize, PartitionBuildResult) -> Result<(), NativeError>,
) -> Result<ExecutionPlanStats, NativeError> {
    let worker_count = result_slots.len();
    let mut stats = ExecutionPlanStats::default();
    let mut remaining = super::dispatch::start(&job_tx, plan.paths.len(), worker_count)?;
    let mut next = 0;
    while next < plan.paths.len() {
        let result = result_rx
            .recv()
            .map_err(|_| NativeError::InvalidInput("parallel parser result queue closed".into()))?;
        window::insert(result_slots, result)?;
        while let Some(result) = result_slots[next % worker_count].take() {
            let result = result?;
            stats.record(result.accounted_bytes, worker_count, plan.transient);
            consume(next, result)?;
            next += 1;
            if let Some(index) = remaining.next() {
                window::send(&job_tx, index)?;
            }
        }
    }
    Ok(stats)
}
