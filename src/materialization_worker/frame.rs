use super::*;

pub(super) fn append(frame: &mut Vec<u8>, payload: &[u8]) -> bool {
    let required = frame.len().saturating_add(payload.len());
    if required > MAX_PROGRESS_FRAME_BYTES
        || frame
            .try_reserve(required.saturating_sub(frame.len()))
            .is_err()
    {
        frame.clear();
        return false;
    }
    frame.extend_from_slice(payload);
    true
}
pub(super) fn record(
    stats: &mut ProgressDrainStats,
    frame: &[u8],
    oversized: bool,
    build_id: &str,
) {
    if oversized {
        stats.oversized_frames += 1;
    } else if let Some(valid) = serde_json::from_slice::<WorkerProgressFrame>(frame)
        .ok()
        .filter(|frame| frame.version == WORKER_PROTOCOL_VERSION && frame.build_id == build_id)
    {
        advisory::forward(&valid);
        stats.valid_frames += 1;
    }
}
