use crate::error::NativeError;
use crate::storage::maintenance_generation_gate::receipts::origin::scope::GenerationOriginScope;
use crate::storage::maintenance_ownership::RootCreationAuthority;

pub(super) fn parent(
    creation: &RootCreationAuthority<'_>,
) -> Result<GenerationOriginScope, NativeError> {
    Ok(GenerationOriginScope {
        root: creation.root_identity(),
        coordination: creation.coordination_identity()?,
        cohort: creation.cohort_identity()?,
        publication_binding: creation.publication_binding_identity()?,
        incarnation: creation.incarnation()?,
    })
}
