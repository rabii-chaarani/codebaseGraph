use crate::storage::maintenance::legacy::engine::{
    CleanupMemory, EnrollmentWork, FixedControlError, LegacyQuiescenceConfirmation, MutationGrant,
};

pub(super) fn run(
    prepared: &mut EnrollmentWork,
    confirmation: Option<&LegacyQuiescenceConfirmation<'_>>,
    grant: &mut MutationGrant,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    if let Some(((), actual_owner)) = super::super::enrollment::apply(
        &mut prepared.scope,
        prepared.needs_confirmation,
        confirmation,
        grant,
        memory,
        &mut |_, _| Ok(()),
    )? {
        prepared.owner = Some(actual_owner);
    }
    Ok(())
}
