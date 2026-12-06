use super::{ActiveSource, FixedControlError, RootedDirectory};
use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::legacy::generations_engine::select_generation_name;

pub(super) fn select(
    root: FileIdentity,
    generations: &RootedDirectory,
    active: &mut ActiveSource,
    current: &[u8],
    cancel: &dyn Fn() -> bool,
) -> Result<bool, FixedControlError> {
    if active.len == 0 {
        select_generation_name(
            generations,
            root,
            current,
            active.version,
            &mut active.name,
            &mut active.len,
            cancel,
        )?;
    }
    Ok(active.len != 0 && active.name[4..active.len] != *current)
}
