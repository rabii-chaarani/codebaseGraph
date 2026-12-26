mod charge;
mod entries;
mod facts;
mod retain;

use super::super::{AdmissionError, CleanupMemory, MaintenanceTarget};
use super::{LegacyConfirmationSource, PreparedLegacyConfirmationSource};

/// Probe each source separately so request-time observations do not retain more payload descriptors.
#[inline(never)]
pub(crate) fn capture_legacy_confirmation_source(
    target: &MaintenanceTarget,
    memory: &CleanupMemory,
) -> Result<LegacyConfirmationSource, AdmissionError> {
    let _reservation = charge::reserve(target, memory)?;
    let mut scratch = charge::scratch(memory)?;
    let entries = entries::legacy_confirmation_entries(target, &mut scratch)?;
    let version = super::facts::legacy_confirmation_version(target)?;
    Ok(facts::legacy_confirmation_facts(&entries, version))
}

pub(crate) use retain::prepare_legacy_confirmation_source;
