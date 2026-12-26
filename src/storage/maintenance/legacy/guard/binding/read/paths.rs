use super::super::super::{
    scope_kind::LegacyScopeKind,
    wire::{component, field},
};
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};

pub(super) struct Name {
    pub(super) bytes: [u8; 256],
    pub(super) len: usize,
}

impl Name {
    pub(super) fn read(bytes: &[u8], len_at: usize, name_at: usize) -> Self {
        Self {
            bytes: field(bytes, name_at),
            len: usize::from(u16::from_le_bytes(field(bytes, len_at))),
        }
    }
}

pub(super) fn validate(
    kind: LegacyScopeKind,
    database: &Name,
    cache: &Name,
) -> Result<(), FixedControlError> {
    if database.len > 255
        || cache.len > 255
        || (kind != LegacyScopeKind::NativeStaging && !component(&database.bytes[..database.len]))
        || !component(&cache.bytes[..cache.len])
        || database.bytes[database.len..]
            .iter()
            .chain(&cache.bytes[cache.len..])
            .any(|byte| *byte != 0)
    {
        return Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ));
    }
    Ok(())
}
