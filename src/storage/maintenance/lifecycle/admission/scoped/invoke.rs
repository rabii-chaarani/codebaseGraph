use super::super::{AdmissionError, EpochAdvance, FixedLockedFile, MutationGrant};
use super::PreparedScopedInvalidation;
use crate::storage::maintenance::lifecycle::ownership::callbacks;

/// An existing exclusive root lease is borrowed and remains held on error or unwind.
pub(crate) fn with_scoped_reference_invalidation<'a>(
    prepared: &mut PreparedScopedInvalidation,
    root_use: Option<&FixedLockedFile>,
    grant: &mut MutationGrant,
    effect_entries: usize,
    validate: &'a mut callbacks::Validate<'a>,
    apply: &'a mut callbacks::Apply<'a>,
) -> Result<EpochAdvance, AdmissionError> {
    prepared.epoch.with_local_validated(
        root_use,
        &mut prepared.read,
        &mut prepared.scratch,
        grant,
        callbacks::Effects {
            entries: effect_entries,
            validate,
            apply,
        },
    )
}
