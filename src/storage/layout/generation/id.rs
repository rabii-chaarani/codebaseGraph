use crate::error::NativeError;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static UNIQUE_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn managed_generation_id() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let seq = UNIQUE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{}-{}-{}", std::process::id(), ts, seq)
}

pub(crate) fn validate_generation_id(generation_id: &str) -> Result<(), NativeError> {
    if !super::identifier::valid(generation_id.as_bytes()) {
        return Err(NativeError::InvalidInput(format!(
            "invalid managed generation id: {generation_id:?}"
        )));
    }
    Ok(())
}
