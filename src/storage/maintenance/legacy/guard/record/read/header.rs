mod geometry;

use super::super::super::{
    phase::LegacyPhase,
    record::image::RECORD_BYTES,
    wire::{component, field},
};
use {crate::storage::locks::FixedControlError, crate::storage::locks::FixedControlProblem};

pub(super) fn read(
    bytes: &[u8],
    version: u64,
) -> Result<(LegacyPhase, [u8; 128], usize), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    geometry::check(bytes)?;
    let phases = [
        LegacyPhase::Active,
        LegacyPhase::Preparing,
        LegacyPhase::Retiring,
        LegacyPhase::Removed,
    ];
    let phase = *phases.get(usize::from(bytes[8])).ok_or_else(invalid)?;
    let len = usize::from(u16::from_le_bytes(field(bytes, 10)));
    let name: [u8; 128] = field(bytes, 296);
    if !valid_member(&name, len) || u64::from_le_bytes(field(bytes, 16)) != version {
        return Err(invalid());
    }
    Ok((phase, name, len))
}

fn valid_member(name: &[u8; 128], len: usize) -> bool {
    name.get(len..)
        .is_some_and(|tail| tail.iter().all(|byte| *byte == 0))
        && (len == 0 || component(&name[..len]))
}
