use super::{FixedControlError, ObservedScope, Search};
use crate::storage::maintenance::legacy::guard::LegacyPhase;

mod name;

pub(super) fn reconcile(
    search: &Search<'_>,
    observed: &mut ObservedScope,
) -> Result<(), FixedControlError> {
    if observed.active.version.is_some() {
        return Ok(());
    }
    let Some(version) = observed.version else {
        return Ok(());
    };
    if version.phase() == LegacyPhase::Removed {
        observed.version = None;
        return Ok(());
    }
    name::update(search, observed)?;
    if observed
        .version
        .is_some_and(|version| version.phase() == LegacyPhase::Removed)
    {
        observed.version = None;
    }
    Ok(())
}
