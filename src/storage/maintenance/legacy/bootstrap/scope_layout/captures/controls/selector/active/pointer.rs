use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance::legacy::guard::invalid;
use crate::storage::managed::ActiveGeneration;
use std::fs::File;
use std::io::Read;

pub(super) fn read(file: &mut File, len: u64) -> Result<ActiveGeneration, FixedControlError> {
    let mut bytes = [0; 1024];
    if len > bytes.len() as u64 {
        return Err(invalid(Problem::InvalidRecord));
    }
    let bytes = &mut bytes[..len as usize];
    file.read_exact(bytes)?;
    let active: ActiveGeneration =
        serde_json::from_slice(bytes).map_err(|_| invalid(Problem::InvalidRecord))?;
    validate_generation_id(&active.generation_id).map_err(|_| invalid(Problem::InvalidRecord))?;
    Ok(active)
}
use crate::storage::layout::generation::validate_generation_id;
