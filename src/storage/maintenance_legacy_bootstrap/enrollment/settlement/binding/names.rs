use crate::storage::locks::{FixedControlError, FixedControlProblem as Problem};
use crate::storage::maintenance_legacy_guard::{component, invalid, Binding};
use std::path::Path;

pub(super) fn encode(
    binding: &mut Binding,
    database: &Path,
    artifact: &Path,
) -> Result<(), FixedControlError> {
    let database = filename(database)?;
    let cache = filename(artifact)?;
    if !component(database) || !component(cache) {
        return Err(invalid(Problem::InvalidRecord));
    }
    binding.database[..database.len()].copy_from_slice(database);
    binding.database_len = database.len();
    binding.cache[..cache.len()].copy_from_slice(cache);
    binding.cache_len = cache.len();
    Ok(())
}

fn filename(path: &Path) -> Result<&[u8], FixedControlError> {
    Ok(path
        .file_name()
        .ok_or_else(|| invalid(Problem::InvalidRecord))?
        .as_encoded_bytes())
}
