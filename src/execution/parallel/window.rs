use super::*;

pub(super) fn reserve(worker_count: usize) -> Result<Vec<Option<Build>>, NativeError> {
    let mut result_slots = Vec::new();
    result_slots.try_reserve(worker_count).map_err(|error| {
        NativeError::Io(std::io::Error::other(format!(
            "failed to reserve parallel result window: {error}"
        )))
    })?;
    result_slots.resize_with(worker_count, || None);
    Ok(result_slots)
}
pub(super) fn insert(
    slots: &mut [Option<Build>],
    (index, result): Completion,
) -> Result<(), NativeError> {
    let slot = index % slots.len();
    if slots[slot].is_some() {
        return Err(NativeError::InvalidInput(
            "parallel parser result window overflowed".to_string(),
        ));
    }
    slots[slot] = Some(result);
    Ok(())
}
pub(super) fn send(tx: &mpsc::SyncSender<usize>, index: usize) -> Result<(), NativeError> {
    tx.send(index)
        .map_err(|_| NativeError::InvalidInput("parallel parser job queue closed".into()))
}
