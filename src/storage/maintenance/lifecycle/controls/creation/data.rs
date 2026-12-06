use super::super::{encode_slot, invalid_control_io, DATA_NAMES};
use super::{write, PublicationFactoryScratch};
use crate::storage::locks::{FileIdentity, RootedDirectory};

pub(super) struct InitializedSlots {
    pub(super) identities: [FileIdentity; 2],
    pub(super) digest: [u8; 32],
}

pub(super) fn initialize(
    root: &RootedDirectory,
    nonce: &[u8; 32],
    scratch: &mut PublicationFactoryScratch,
    initial: &[u8],
) -> std::io::Result<InitializedSlots> {
    let first =
        encode_slot(&mut scratch.slot, nonce, 0, initial).map_err(|_| invalid_control_io())?;
    let data0 = write::create(root, DATA_NAMES[0], &scratch.slot, &mut scratch.readback)?;
    encode_slot(&mut scratch.slot, nonce, 0, b"").map_err(|_| invalid_control_io())?;
    let data1 = write::create(root, DATA_NAMES[1], &scratch.slot, &mut scratch.readback)?;
    Ok(InitializedSlots {
        identities: [data0, data1],
        digest: first.digest,
    })
}
