use super::super::super::{decode_slot, DATA_NAMES, SLOT_BYTES};
use super::super::read_exact_image;
use super::{invalid_control_io, NativeError, RootPublicationLease, PAYLOAD_BYTES};
use crate::storage::locks::file_identity;

pub(super) fn copy_payload(
    lease: &RootPublicationLease<'_, '_>,
    output: &mut [u8; PAYLOAD_BYTES],
) -> Result<usize, NativeError> {
    let active = lease.commit.active;
    let file = lease.directory.open_readonly_file(DATA_NAMES[active])?;
    if file_identity(&file)? != lease.binding.data[active] {
        return Err(invalid_control_io().into());
    }
    let image = read_exact_image::<SLOT_BYTES>(&file)?;
    let fact = decode_slot(&image, &lease.binding.incarnation).map_err(|_| invalid_control_io())?;
    if fact.generation != lease.commit.generation || fact.digest != lease.commit.slot_digest {
        return Err(invalid_control_io().into());
    }
    output.fill(0);
    output[..fact.payload_len].copy_from_slice(&image[56..56 + fact.payload_len]);
    Ok(fact.payload_len)
}
