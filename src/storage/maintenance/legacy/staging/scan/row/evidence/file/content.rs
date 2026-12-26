use super::{Scanner, StagingIssue, StagingRowWitness};

impl Scanner<'_> {
    pub(super) fn verify_content(&self, row: &StagingRowWitness) -> Result<(), StagingIssue> {
        let mut hash = [0; 64];
        let length = self.key(row.fields[7], &mut hash)?;
        if length != 64
            || hash
                .iter()
                .any(|byte| !byte.is_ascii_hexdigit() || byte.is_ascii_uppercase())
        {
            return Err(StagingIssue::Unknown);
        }
        Ok(())
    }
}
