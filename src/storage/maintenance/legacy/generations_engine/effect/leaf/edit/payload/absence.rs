use super::{invalid, FixedControlError, Removal};
use crate::storage::maintenance::legacy::generations_engine::optional_file;

pub(super) fn verify(removal: &Removal<'_>) -> Result<(), FixedControlError> {
    if (!removal.cache_leaf || removal.cache.is_some())
        && optional_file(removal.parent, removal.name)?.is_some()
    {
        return Err(invalid());
    }
    Ok(())
}
