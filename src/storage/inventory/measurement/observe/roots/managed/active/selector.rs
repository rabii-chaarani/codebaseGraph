use std::io;

use crate::storage::layout::generation::validate_generation_id;
use crate::storage::locks::RootedDirectory;
use crate::storage::managed::ActiveGeneration;

mod bounded;

pub(super) fn read(root: &RootedDirectory) -> io::Result<ActiveGeneration> {
    let mut file = root.open_readonly_file(b"active.json")?;
    let mut bytes = [0u8; 1024];
    if file.metadata()?.len() > bytes.len() as u64 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    let read = bounded::fill(&mut file, &mut bytes)?;
    let active: ActiveGeneration =
        serde_json::from_slice(&bytes[..read]).map_err(|_| io::ErrorKind::InvalidData)?;
    validate_generation_id(&active.generation_id).map_err(|_| io::ErrorKind::InvalidData)?;
    Ok(active)
}
