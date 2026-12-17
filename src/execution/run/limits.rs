use super::*;
pub(super) fn spill_bytes(mib: u64) -> Result<usize, NativeError> {
    usize::try_from(mib)
        .ok()
        .and_then(|mib| mib.checked_mul(1024 * 1024))
        .ok_or_else(|| {
            NativeError::InvalidInput(
                "spill chunk size cannot be represented on this platform".into(),
            )
        })
}
