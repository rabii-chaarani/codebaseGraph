use super::{Observation, PreparedLegacyScope};
use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use crate::storage::maintenance::lifecycle::admission::legacy_confirmation_version_from_records;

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
