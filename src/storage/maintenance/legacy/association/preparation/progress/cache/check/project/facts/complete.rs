use crate::storage::maintenance::legacy::association::{LegacyIssue, LegacyProjectedFact};

use super::Facts;

impl Facts {
    pub(in super::super) fn complete(self) -> Result<[LegacyProjectedFact; 5], LegacyIssue> {
        if self.count != self.selected.len() {
            return Err(LegacyIssue::Unknown);
        }
        let mut domains = [0u8; 4];
        for fact in self.selected {
            let index = usize::try_from(fact.domain.checked_sub(1).ok_or(LegacyIssue::Unknown)?)
                .map_err(|_| LegacyIssue::Unknown)?;
            *domains.get_mut(index).ok_or(LegacyIssue::Unknown)? += 1;
        }
        if domains != [1, 1, 1, 2] {
            return Err(LegacyIssue::Unknown);
        }
        Ok(self.selected)
    }
}
