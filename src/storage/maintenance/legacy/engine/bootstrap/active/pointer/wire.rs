use crate::storage::maintenance::legacy::engine::{invalid, FixedControlError};

use crate::storage::layout::generation::validate_generation_id;
use crate::storage::managed::ActiveGeneration;
use std::{fs::File, io::Read};

pub(super) fn generation(file: &mut File, length: u64) -> Result<String, FixedControlError> {
    if length > 1024 {
        return Err(invalid());
    }
    let mut bytes = [0; 1024];
    let wire = &mut bytes[..length as usize];
    file.read_exact(wire)?;
    let active: ActiveGeneration = serde_json::from_slice(wire).map_err(|_| invalid())?;
    if active.schema_version != 2 {
        return Err(invalid());
    }
    validate_generation_id(&active.generation_id).map_err(|_| invalid())?;
    Ok(active.generation_id)
}
