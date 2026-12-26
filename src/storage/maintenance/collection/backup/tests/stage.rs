use super::super::*;

/// Noncreating qualification observation of the actual durable role control.
/// A released cursor is distinguishable from an uninitialized installation.
#[cfg(all(test, debug_assertions))]
pub(crate) fn backup_control_stage_for_test(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<Option<u8>, FixedControlError> {
    let domain = if let Some(pair) = &target.direct_pair {
        ReferenceDomain::for_direct_paths(&pair.database, &pair.manifest)
    } else {
        ReferenceDomain::for_managed_root(target.storage_root.as_ref().ok_or_else(changed)?)
    }
    .map_err(|_| changed())?;
    let epoch =
        match crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch(&domain)
            .map_err(|_| changed())?
        {
            crate::storage::maintenance::lifecycle::ownership::EpochObservation::Verified(
                epoch,
            ) => epoch,
            _ => return Err(changed()),
        };
    let ready = admission::prepare_canonical(target, &domain, &epoch, memory)?;
    let metadata = admission::prepare_private_metadata(target, &ready.origin_scope(), memory)?;
    match metadata.payload() {
        Some(payload) if payload.starts_with(b"CGBACK01") => {
            Ok(Some(RestoreControl::decode(payload)?.record.stage))
        }
        Some(payload) if payload.len() == SAVED_CURSOR_BYTES => {
            crate::storage::maintenance::MaintenanceCursor::decode(
                payload.try_into().unwrap(),
                ready.origin_scope().incarnation,
            )
            .map_err(|_| changed())?;
            Ok(Some(0))
        }
        _ => Ok(None),
    }
}
