mod extent;
mod prefix;

use super::{invalid, AdmissionError, MutationGrant, PrivateMetadataMutation, Problem};

impl PrivateMetadataMutation<'_> {
    pub(super) fn preflight(
        &mut self,
        offset: u64,
        bytes: &[u8],
        grant: &mut MutationGrant,
    ) -> Result<u64, AdmissionError> {
        let end = self.checked_append_end(offset, bytes)?;
        if self.stream_len < offset || self.stream_len > end {
            return Err(invalid(Problem::Changed));
        }
        let partial = (self.stream_len - offset) as usize;
        self.spend(if partial == 0 { 2 } else { 3 })?;
        if partial > 0 {
            prefix::verify(
                self.stream,
                offset,
                &mut self.read[..partial],
                &bytes[..partial],
                grant,
            )?;
        }
        Ok(end)
    }
}
