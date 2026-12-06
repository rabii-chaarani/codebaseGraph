use super::{Ready, Request};
use crate::storage::locks::FixedControlError;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};
use {
    crate::storage::maintenance::legacy::bootstrap::enrollment::admission::accept,
    crate::storage::maintenance::legacy::bootstrap::enrollment::custody::acquire,
    crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::controls::borrow,
    crate::storage::maintenance::legacy::bootstrap::enrollment::settlement::read,
    crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope,
};

pub(in crate::storage::maintenance::legacy::bootstrap::enrollment) fn prepare<'a>(
    prepared: &mut PreparedLegacyScope,
    request: Request<'a, '_, '_>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Ready<'a>, FixedControlError> {
    let permission = accept(prepared, &request, grant, memory)?;
    let custody = acquire(
        prepared,
        permission.permits_creation(),
        request.automatic,
        grant,
        memory,
    )?;
    let accepted = read(prepared, &borrow(&custody), &permission, grant)?;
    Ok(Ready {
        permission,
        custody,
        accepted,
    })
}
