use super::FrameFiles;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch,
};
use crate::storage::maintenance::collection::budget::MutationGrant;
use crate::storage::maintenance::lifecycle::controls::terminal_invalid;

impl FrameFiles {
    pub(in super::super) fn check(
        &self,
        scratch: &mut FixedControlScratch,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        for (path, stamp) in self.paths.iter().zip(self.stamps) {
            grant.take_entry()?;
            match (
                open_fixed_control(path, FixedControlKind::File, false, scratch),
                stamp,
            ) {
                (Ok(file), Some(stamp)) => stamp.recheck(&file)?,
                (Err(FixedControlError::Io(error)), None)
                    if error.kind() == std::io::ErrorKind::NotFound => {}
                (Err(error), _) => return Err(error),
                _ => return Err(terminal_invalid()),
            }
        }
        Ok(())
    }
}
