use super::super::super::super::locks::{
    read_fixed_range, FixedControlError, COORDINATION_HEADER_BYTES,
};
use std::fs::File;

type Header = [u8; COORDINATION_HEADER_BYTES];

pub(in crate::storage::maintenance_legacy_guard::prepared) fn read(
    gate: &File,
    owner: &File,
) -> Result<(Header, Header), FixedControlError> {
    let mut gate_header = [0; COORDINATION_HEADER_BYTES];
    let mut owner_header = [0; COORDINATION_HEADER_BYTES];
    read_fixed_range(gate, 0, &mut gate_header)?;
    read_fixed_range(owner, 0, &mut owner_header)?;
    Ok((gate_header, owner_header))
}
