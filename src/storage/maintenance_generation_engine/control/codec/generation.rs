use crate::storage::locks::FixedControlError;
use crate::storage::maintenance_generation_gate::names::component::component;

use super::invalid_wire;

pub(super) fn decode(b: &[u8]) -> Result<[u8; 128], FixedControlError> {
    let generation: [u8; 128] = b[88..216].try_into().unwrap();
    let len = usize::from(b[10]);
    if len == 0
        || len > 128
        || !component(&generation[..len])
        || generation[len..].iter().any(|v| *v != 0)
    {
        return Err(invalid_wire());
    }

    Ok(generation)
}
