use super::{Observation, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_admission::legacy_confirmation_version_from_records;
use crate::storage::maintenance_legacy_guard::invalid;

pub(super) fn verify(
    prepared: &PreparedLegacyScope,
    observed: &Observation,
) -> Result<(), FixedControlError> {
    let actual = legacy_confirmation_version_from_records(&observed.binding, &observed.record);
    if prepared
        .confirmation_source
        .as_ref()
        .and_then(|source| source.version)
        != Some(actual)
    {
        return Err(invalid(Problem::Changed));
    }
    Ok(())
}
