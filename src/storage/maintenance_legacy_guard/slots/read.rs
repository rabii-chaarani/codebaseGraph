use super::super::super::locks::{read_fixed_range, FixedControlError};
use super::super::disk::{SELECTOR, SLOT0, SLOT1};
use super::Images;
use std::fs::File;

impl Images {
    pub(in crate::storage::maintenance_legacy_guard) fn read(
        &mut self,
        state: &File,
    ) -> Result<(), FixedControlError> {
        read_fixed_range(state, SLOT0, &mut self.slots[0])?;
        read_fixed_range(state, SLOT1, &mut self.slots[1])?;
        Ok(read_fixed_range(state, SELECTOR, &mut self.selector)?)
    }
}
