use super::super::{open_fixed_control, AdmissionError, FixedControlScratch};
use super::Entry;
use std::fs::File;

impl Entry {
    pub(in crate::storage::maintenance::lifecycle::admission) fn open(
        &self,
        scratch: &mut FixedControlScratch,
        writable: bool,
    ) -> Result<File, AdmissionError> {
        open_fixed_control(&self.path, self.kind, writable, scratch)
    }
}
