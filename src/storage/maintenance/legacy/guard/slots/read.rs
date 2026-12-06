use super::super::disk::{SELECTOR, SLOT0, SLOT1};
use super::Images;
use std::fs::File;
use {crate::storage::locks::read_fixed_range, crate::storage::locks::FixedControlError};

impl Images {
    pub(in crate::storage::maintenance::legacy::guard) fn read(
        &mut self,
        state: &File,
    ) -> Result<(), FixedControlError> {
        read_fixed_range(state, SLOT0, &mut self.slots[0])?;
        read_fixed_range(state, SLOT1, &mut self.slots[1])?;
        Ok(read_fixed_range(state, SELECTOR, &mut self.selector)?)
    }
}
