use super::{Entry, FrameFiles};
use crate::storage::locks::{
    open_fixed_control, FixedControlError, FixedControlKind, FixedControlScratch,
};
use crate::storage::maintenance::lifecycle::controls::read_exact_image;
use std::fs::File;

impl FrameFiles {
    pub(in super::super) fn open(
        &self,
        entry: Entry,
        scratch: &mut FixedControlScratch,
    ) -> Result<File, FixedControlError> {
        open_fixed_control(self.path(entry), FixedControlKind::File, false, scratch)
    }
    pub(in super::super) fn open_for_lock(
        &self,
        entry: Entry,
        scratch: &mut FixedControlScratch,
    ) -> Result<File, FixedControlError> {
        open_fixed_control(self.path(entry), FixedControlKind::File, true, scratch)
    }

    pub(in super::super) fn read<const N: usize>(
        &self,
        entry: Entry,
        scratch: &mut FixedControlScratch,
    ) -> Result<[u8; N], FixedControlError> {
        Ok(read_exact_image::<N>(&self.open(entry, scratch)?)?)
    }
}
