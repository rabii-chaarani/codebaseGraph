use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::ownership::RootCreationAuthority;

pub(super) fn parent(
    creation: &RootCreationAuthority<'_>,
) -> Result<RootOriginBinding, NativeError> {
    Ok(RootOriginBinding {
        root: creation.root_identity(),
        coordination: creation.coordination_identity()?,
        cohort: creation.cohort_identity()?,
        publication_binding: creation.publication_binding_identity()?,
        incarnation: creation.incarnation()?,
    })
}
