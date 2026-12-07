use super::{invalid, AdmissionError, PrivateMetadataMutation, Problem};

impl PrivateMetadataMutation<'_> {
    pub(super) fn checked_append_end(
        &self,
        offset: u64,
        bytes: &[u8],
    ) -> Result<u64, AdmissionError> {
        if !self.usable || bytes.is_empty() || bytes.len() > 4096 || bytes.len() > self.read.len() {
            return Err(invalid(Problem::BufferTooSmall));
        }
        let end = offset
            .checked_add(bytes.len() as u64)
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        Ok(end)
    }
}
