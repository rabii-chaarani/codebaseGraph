use super::super::super::maintenance_controls::RootPublicationLease;
use super::OriginScope;

pub(in crate::storage::maintenance_origin::artifact) fn scope(
    lease: &RootPublicationLease<'_, '_>,
) -> OriginScope {
    OriginScope {
        root: lease.binding().root,
        coordination: lease.binding().coordination,
        cohort: lease.root_cohort_identity(),
        publication_binding: lease.publication_binding_identity(),
        selector: lease.binding().selector,
        incarnation: lease.binding().incarnation,
    }
}

pub(in crate::storage::maintenance_origin::artifact) fn validated(
    lease: &RootPublicationLease<'_, '_>,
) -> Result<OriginScope, crate::error::NativeError> {
    if !lease.revalidate_existing()? {
        return Err(crate::error::NativeError::InvalidInput(
            "artifact_origin_scope_changed".into(),
        ));
    }
    Ok(scope(lease))
}
