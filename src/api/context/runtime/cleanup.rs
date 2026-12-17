use super::*;
// Required recovery may have no run journal to replay while optional cleanup
// controls remain unusable. Keep that legacy pending diagnostic conservative
// through fixed, noncreating observations; do not scan or repair graph state.
pub(super) fn managed_cleanup_controls_pending(layout: &ManagedLayout) -> bool {
    use {
        crate::storage::maintenance::lifecycle::ownership::observe_reference_epoch,
        crate::storage::maintenance::lifecycle::ownership::EpochObservation,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
    };
    let Ok(domain) = ReferenceDomain::managed(layout) else {
        return true;
    };
    let Ok(EpochObservation::Verified(epoch)) = observe_reference_epoch(&domain) else {
        return true;
    };
    if epoch.counter() == u64::MAX {
        return true;
    }
    match fs::symlink_metadata(domain.artifact_root().join(".reference-epoch")) {
        Ok(metadata) => !metadata.is_file() || metadata.permissions().readonly(),
        Err(_) => true,
    }
}
