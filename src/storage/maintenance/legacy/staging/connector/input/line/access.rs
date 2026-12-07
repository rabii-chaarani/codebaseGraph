use super::{Line, StagingIssue};

impl Line {
    #[cfg(test)]
    pub(in crate::storage::maintenance::legacy::staging::connector) fn full(&self) -> &[u8] {
        &self.buffer[..self.len]
    }

    pub(in crate::storage::maintenance::legacy::staging::connector) fn body(
        &self,
    ) -> Result<&[u8], StagingIssue> {
        if self.len < 2 || self.buffer[self.len - 2] != b'\r' {
            return Err(StagingIssue::Unknown);
        }
        Ok(&self.buffer[..self.len - 2])
    }
}
