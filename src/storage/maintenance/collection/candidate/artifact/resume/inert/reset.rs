use super::super::super::journal::verify_reset;
use super::{metadata_work, CandidateError, Resume, Work};

impl Resume<'_> {
    pub(super) fn reset(mut self) -> Result<Work, CandidateError> {
        let length = verify_reset(&self.slot, &self.leaf, self.probe.cancel)?;
        self.slot.control.leaf = None;
        let mut work = metadata_work(
            self.slot.metadata,
            &self.slot.control,
            self.probe.memory,
            None,
        )?;
        if let Work::Metadata { reset, .. } = &mut work {
            *reset = (length != 0).then_some(length);
        }
        Ok(work)
    }
}
