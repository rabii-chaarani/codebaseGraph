use crate::storage::locks::{FixedControlError, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::{invalid, LegacyNativeScope};

mod image;
mod refresh;

pub(in super::super) use image::read_active;

pub(in crate::storage::maintenance::legacy::generations_engine) fn check_current_facts(
    mode: LegacyNativeScope,
    current: Option<FixedFileStamp>,
    root: &RootedDirectory,
) -> Result<(), FixedControlError> {
    if mode == LegacyNativeScope::ManagedGeneration {
        current
            .ok_or_else(invalid)?
            .recheck(&root.open_readonly_file(b"active.json")?)?;
    }
    Ok(())
}
