use super::FrameFiles;
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch,
};

impl FrameFiles {
    pub(in super::super) fn recheck_present(
        &self,
        scratch: &mut FixedControlScratch,
    ) -> Result<(), FixedControlError> {
        for (path, stamp) in self.paths.iter().zip(self.stamps) {
            if let Some(stamp) = stamp {
                stamp.recheck(&open_fixed_control(
                    path,
                    FixedControlKind::File,
                    false,
                    scratch,
                )?)?;
            }
        }
        Ok(())
    }
}
