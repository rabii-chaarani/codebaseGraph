use super::{copy_bytes, Error, Ledger};
use crate::storage::maintenance_ownership::{
    encode_reference_epoch, legacy_coverage::errors::native, ReferenceDomain, ReferenceEpochRecord,
};
use sha2::{Digest, Sha256};

pub(in crate::storage::maintenance_ownership::legacy_coverage::images) fn epoch(
    domain: &ReferenceDomain,
    ledger: Ledger,
    out: &mut [u8],
) -> Result<usize, Error> {
    let mut incarnation = [0; 32]; // Stable per enrolled bootstrap, not a new epoch on replay.
    incarnation.copy_from_slice(&Sha256::digest(ledger.operation));
    let bytes = encode_reference_epoch(&ReferenceEpochRecord {
        version: 2,
        root: ledger.binding.artifact,
        use_lock: ledger.binding.coordination,
        use_incarnation: ledger.binding.nonce,
        cohort: ledger.ids[5],
        scope: domain.scope.clone(),
        incarnation,
        activity: ledger.ids[16],
        serial: ledger.ids[17],
        counter: 0,
        covered: true,
    })
    .map_err(native)?;
    Ok(copy_bytes(&bytes, out))
}
