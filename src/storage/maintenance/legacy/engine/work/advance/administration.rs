use crate::storage::maintenance::legacy::engine::{
    AdministrativeWork, CleanupMemory, FixedControlError, LegacyQuiescenceConfirmation,
    MutationGrant,
};

pub(super) fn run(
    prepared: &mut AdministrativeWork,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<bool, FixedControlError> {
    let enrollment = &mut prepared.enrollment;
    let coverage = &mut prepared.coverage;
    let result = super::super::enrollment::apply(
        &mut enrollment.scope,
        enrollment.needs_confirmation,
        confirmation,
        grant,
        memory,
        &mut |authority, grant| match coverage.as_mut() {
            Some(coverage) => coverage.advance(authority, grant),
            None => Ok(false),
        },
    )?;
    if let Some((done, actual_owner)) = result {
        enrollment.owner = Some(actual_owner);
        prepared.covered = done;
    }
    Ok(!prepared.covered)
}
