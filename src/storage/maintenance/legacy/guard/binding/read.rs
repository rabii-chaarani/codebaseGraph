mod header;
mod paths;

use super::super::{
    binding::image::BINDING_BYTES,
    wire::{field, read_id},
};
use super::Binding;
use std::fs::File;
use {crate::storage::locks::read_fixed_range, crate::storage::locks::FixedControlError};

pub(in crate::storage::maintenance::legacy::guard) fn decode(
    bytes: &[u8; BINDING_BYTES],
) -> Result<Binding, FixedControlError> {
    let kind = header::kind(bytes)?;
    let database = paths::Name::read(bytes, 208, 216);
    let cache = paths::Name::read(bytes, 210, 472);
    paths::validate(kind, &database, &cache)?;
    Ok(Binding {
        kind,
        root: read_id(&bytes[16..32]),
        gate: read_id(&bytes[32..48]),
        state: read_id(&bytes[48..64]),
        owner: read_id(&bytes[64..80]),
        nonce: field(bytes, 80),
        owner_nonce: field(bytes, 112),
        key: field(bytes, 144),
        database: database.bytes,
        database_len: database.len,
        cache: cache.bytes,
        cache_len: cache.len,
        repository: read_id(&bytes[728..744]),
    })
}

pub(in crate::storage::maintenance::legacy::guard) fn read_into(
    file: &File,
    bytes: &mut [u8; BINDING_BYTES],
) -> Result<Binding, FixedControlError> {
    read_fixed_range(file, 0, bytes)?;
    decode(bytes)
}

pub(in crate::storage::maintenance::legacy::guard) fn read(
    file: &File,
) -> Result<Binding, FixedControlError> {
    read_into(file, &mut [0; BINDING_BYTES])
}
