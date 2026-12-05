use super::{Ready, Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_budget::{CleanupMemory, MutationGrant};
use crate::storage::maintenance_legacy_bootstrap::{
    enrollment::{
        admission::accept,
        custody::acquire,
        settlement::{controls::borrow, read},
    },
    PreparedLegacyScope,
};

pub(in crate::storage::maintenance_legacy_bootstrap::enrollment) fn prepare<'a>(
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
