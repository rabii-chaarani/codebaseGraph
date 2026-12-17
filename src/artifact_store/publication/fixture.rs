use super::*;
struct PreparedInterruption;
pub(super) struct Reset;
/// Fixture-only interruption after the real producer has durably prepared its
/// payload and receipt. No test constructs authority or receipt bytes.
#[cfg(test)]
pub(crate) fn leave_prepared_temporary_for_test(
    store: &ArtifactStore,
    key: &str,
    partition: &GraphPartition,
) -> Result<(), NativeError> {
    PRODUCER_HOOK.with(|hook| {
        assert!(
            hook.borrow().is_none(),
            "producer fixture hooks cannot nest"
        );
        *hook.borrow_mut() = Some(Box::new(|stage, _| {
            if stage == "prepared" {
                std::panic::panic_any(PreparedInterruption);
            }
        }));
    });
    let reset = Reset;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        store.store_partition(key, partition)
    }));
    drop(reset);
    match result {
        Err(payload) if payload.is::<PreparedInterruption>() => Ok(()),
        Err(payload) => std::panic::resume_unwind(payload),
        Ok(Err(error)) => Err(error),
        Ok(Ok(_)) => Err(NativeError::InvalidInput(
            "producer_preparation_fault_not_reached".into(),
        )),
    }
}
