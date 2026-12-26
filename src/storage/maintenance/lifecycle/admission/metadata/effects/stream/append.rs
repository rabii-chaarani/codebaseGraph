use super::super::super::super::{invalid, AdmissionError, MutationGrant, Problem};
mod preflight;

use super::super::PrivateMetadataMutation;

impl PrivateMetadataMutation<'_> {
    /// Exact bounded inert append. A durable S3 AppendIntent must already bind
    /// these bytes/offset/sourceE/G. Partial own prefixes can be rewritten only
    /// when they match; unknown tails are retained, never truncated/adopted.
    pub(crate) fn append_frame(
        &mut self,
        offset: u64,
        bytes: &[u8],
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        let end = self.preflight(offset, bytes, grant)?;
        self.usable = false;
        let stream = self.stream;
        self.range(stream, offset, bytes, grant)?;
        if stream.metadata()?.len() != end {
            return Err(invalid(Problem::Changed));
        }
        self.stream_len = end;
        self.usable = true;
        Ok(())
    }
}
