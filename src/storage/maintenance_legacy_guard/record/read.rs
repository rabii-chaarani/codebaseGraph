mod checkpoints;
mod header;
mod slot;

use super::super::super::locks::FixedControlError;
use super::super::wire::{field, read_id};
use super::Record;

pub(in crate::storage::maintenance_legacy_guard) fn decode(
    bytes: &[u8],
    version: u64,
) -> Result<Record, FixedControlError> {
    let (phase, member_name, member_len) = header::read(bytes, version)?;
    let flags = bytes[9];
    Ok(Record {
        phase,
        version,
        member: read_id(&bytes[24..40]),
        database: checkpoints::stamp(bytes, 40, flags & 2 != 0)?,
        manifest: checkpoints::stamp(bytes, 120, flags & 4 != 0)?,
        cache: read_id(&bytes[200..216]),
        root_use: read_id(&bytes[216..232]),
        confirmation: field(bytes, 232),
        job: field(bytes, 264),
        member_name,
        member_len,
        freeze_cache: flags & 1 != 0,
        operator_generation: u64::from_le_bytes(field(bytes, 424)),
        operator_pending: flags & 8 != 0,
        pending_source_stamp: checkpoints::stamp(bytes, 432, flags & 16 != 0)?,
        root_default_source: checkpoints::source(bytes, flags & 32 != 0)?,
    })
}

pub(in crate::storage::maintenance_legacy_guard) use slot::{decode_payload, validate_slot};
