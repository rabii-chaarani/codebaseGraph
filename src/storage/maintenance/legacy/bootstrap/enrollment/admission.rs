mod checks;

use super::{
    intake::Request,
    permission::{claim::Claim, Permission},
};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MutationGrant,
};

pub(super) fn accept<'a>(
    prepared: &mut PreparedLegacyScope,
    request: &Request<'a, '_, '_>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<Permission<'a>, FixedControlError> {
    let automatic = request.automatic.is_some();
    checks::verify(
        prepared,
        request.confirmation,
        request.cohort,
        automatic,
        grant,
        memory,
    )?;
    Ok(Permission {
        confirmation: request.confirmation.map(|claim| Claim {
            generation: claim.generation(),
            source: claim.source(),
        }),
        cohort: request.cohort.map(|proof| Claim {
            generation: proof.operator_generation,
            source: proof.default_source.as_ref(),
        }),
        automatic,
    })
}
