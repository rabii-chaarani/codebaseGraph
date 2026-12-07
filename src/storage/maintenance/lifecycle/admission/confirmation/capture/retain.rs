mod open;

use super::super::super::MutationGrant;
use super::super::facts::legacy_confirmation_version;
use super::{
    charge, entries, facts, AdmissionError, CleanupMemory, MaintenanceTarget,
    PreparedLegacyConfirmationSource,
};

/// Noncreating request capture. Missing entries cannot approve later replacements.
#[inline(never)]
pub(crate) fn prepare_legacy_confirmation_source(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<PreparedLegacyConfirmationSource, AdmissionError> {
    let reservation = charge::reserve(target, memory)?;
    let mut scratch = charge::scratch(memory)?;
    let entries = entries::legacy_confirmation_entries(target, &mut scratch)?;
    let pins = open::pin(&entries, &mut scratch)?;
    let version = legacy_confirmation_version(target)?;
    let facts = facts::legacy_confirmation_facts(&entries, version);
    let owner = PreparedLegacyConfirmationSource {
        entries,
        pins,
        facts,
        _memory: reservation,
    };
    owner.recheck(&mut scratch, &mut MutationGrant::start())?;
    Ok(owner)
}
