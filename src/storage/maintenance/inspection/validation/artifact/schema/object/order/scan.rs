use crate::storage::maintenance::inspection::validation::ValidationIssue;

use super::Seen;

impl Seen {
    pub(in super::super) fn observe(&mut self, index: usize) -> Result<bool, ValidationIssue> {
        let bit = 1 << index;
        if self.present & bit != 0 {
            return Err(ValidationIssue::NonProducer);
        }
        let ordered = self.previous.is_none_or(|previous| index >= previous);
        self.previous = Some(index);
        self.present |= bit;
        Ok(ordered)
    }

    pub(in super::super) fn require(&self, required: u64) -> Result<(), ValidationIssue> {
        if self.present & required != required {
            return Err(ValidationIssue::Schema);
        }
        Ok(())
    }
}
