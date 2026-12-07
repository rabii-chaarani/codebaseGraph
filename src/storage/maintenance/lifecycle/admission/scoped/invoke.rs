use super::super::{AdmissionError, EpochAdvance, FixedLockedFile, MutationGrant};
use super::{FixedControlScratch, PreparedScopedInvalidation};

pub(crate) fn with_scoped_reference_invalidation(
    prepared: &mut PreparedScopedInvalidation,
    grant: &mut MutationGrant,
    effect_entries: usize,
    validate: &mut impl FnMut(
        &mut FixedControlScratch,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
    apply: &mut impl FnMut(EpochAdvance, &mut MutationGrant) -> Result<(), AdmissionError>,
) -> Result<EpochAdvance, AdmissionError> {
    prepared.epoch.with_local_validated(
        &mut prepared.read,
        &mut prepared.scratch,
        grant,
        effect_entries,
        validate,
        apply,
    )
}

/// Existing actual Exclusive root ownership is borrowed, never reacquired or
/// replaced by a marker. Error/unwind leaves the caller's real lease intact.
pub(crate) fn with_scoped_reference_invalidation_owned_root(
    prepared: &mut PreparedScopedInvalidation,
    root_use: &FixedLockedFile,
    grant: &mut MutationGrant,
    effect_entries: usize,
    validate: &mut impl FnMut(
        &mut FixedControlScratch,
        &mut MutationGrant,
    ) -> Result<(), AdmissionError>,
    apply: &mut impl FnMut(EpochAdvance, &mut MutationGrant) -> Result<(), AdmissionError>,
) -> Result<EpochAdvance, AdmissionError> {
    prepared.epoch.with_local_validated_owned_root(
        Some(root_use),
        &mut prepared.read,
        &mut prepared.scratch,
        grant,
        effect_entries,
        validate,
        apply,
    )
}
