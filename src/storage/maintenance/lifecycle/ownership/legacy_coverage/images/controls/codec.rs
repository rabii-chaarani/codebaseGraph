use super::super::Problem;
mod commit;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::images) use self::commit::selector;

use super::{Error, Ledger};
use crate::storage::locks::FileIdentity;
use {
    crate::storage::maintenance::lifecycle::controls::encode_slot,
    crate::storage::maintenance::lifecycle::controls::PublisherBinding,
    crate::storage::maintenance::lifecycle::controls::BINDING_BYTES,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::images) fn slot(
    out: &mut [u8],
    nonce: &[u8; 32],
    initial: &[u8],
) -> Result<usize, Error> {
    encode_slot(&mut out[..SLOT_BYTES], nonce, 0, initial)
        .map_err(|_| Error::Invalid(Problem::Changed))
        .map(|_| SLOT_BYTES)
}

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::images) fn publication(
    out: &mut [u8],
    ledger: Ledger,
    data: [FileIdentity; 2],
    selector: FileIdentity,
    stream: FileIdentity,
) -> Result<usize, Error> {
    PublisherBinding {
        root: ledger.binding.artifact,
        coordination: ledger.binding.coordination,
        data,
        selector,
        stream: Some(stream),
        incarnation: ledger.binding.nonce,
    }
    .encode(&mut out[..BINDING_BYTES])
    .map_err(|_| Error::Invalid(Problem::Changed))?;
    Ok(BINDING_BYTES)
}
