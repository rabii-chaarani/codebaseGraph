use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::encode_slot,
    crate::storage::maintenance::lifecycle::controls::SLOT_BYTES,
};

use super::super::super::errors::invalid;
use super::super::super::record::RemovalState;
use super::super::super::transport::names::DATA;
use super::super::files::create_image;

pub(super) fn write(
    root: &RootedDirectory,
    nonce: [u8; 32],
) -> Result<([FileIdentity; 2], [u8; 32]), NativeError> {
    let mut slot = [0; SLOT_BYTES];
    let fact =
        encode_slot(&mut slot, &nonce, 0, &RemovalState::Idle.encode()).map_err(|_| invalid())?;
    let data0 = create_image(root, DATA[0], &slot)?;
    encode_slot(&mut slot, &nonce, 0, b"").map_err(|_| invalid())?;
    let data1 = create_image(root, DATA[1], &slot)?;

    Ok(([data0, data1], fact.digest))
}
