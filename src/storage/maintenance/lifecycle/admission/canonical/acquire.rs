use crate::storage::maintenance::lifecycle::admission::{
    AdmissionError, CanonicalMutation, EpochAdvance, MutationGrant, PreparedCanonical,
};

mod frame;
mod handles;
mod verify;

/// Fresh grant starts in the real dispatcher BEFORE this call. `effect_entries`
/// reserves the ENTIRE known callback effect cost before E changes. Each effect
/// uses check_time; it must not try to renew the grant or park this authority.
pub(crate) fn with_prepared_canonical(
    prepared: &mut PreparedCanonical,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut impl FnMut(&CanonicalMutation<'_>, &mut MutationGrant) -> Result<(), AdmissionError>,
) -> Result<EpochAdvance, AdmissionError> {
    grant.check()?;
    let held = handles::acquire(prepared, grant)?;
    frame::run(prepared, &held, grant, effect_entries, apply)
}
