use super::Problem;
mod reference;

pub(super) use self::reference::epoch;

use super::{copy_bytes, Error, Ledger};
use crate::storage::locks::encode_coordination_incarnation;
use {
    crate::storage::maintenance::lifecycle::ownership::ArtifactCohortRecord,
    crate::storage::maintenance::lifecycle::ownership::CohortOrigin,
};

pub(super) fn cohort(ledger: Ledger, out: &mut [u8]) -> Result<usize, Error> {
    let record = ArtifactCohortRecord {
        version: 2,
        root: ledger.binding.artifact,
        coordination: ledger.binding.coordination,
        coordination_incarnation: ledger.binding.nonce,
        origin: CohortOrigin::ControlledMigration,
    };
    let bytes = serde_json::to_vec(&record).map_err(|_| Error::Invalid(Problem::Changed))?;
    Ok(copy_bytes(&bytes, out))
}

pub(super) fn coordination(ledger: Ledger, out: &mut [u8]) -> usize {
    copy_bytes(&encode_coordination_incarnation(ledger.binding.nonce), out)
}
