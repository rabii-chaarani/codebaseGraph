mod truncate;

use super::super::super::super::{invalid, AdmissionError, MutationGrant, Problem};
use super::super::PrivateMetadataMutation;

impl PrivateMetadataMutation<'_> {
    /// S3 must first durably publish its verified RESET_INTENT after Done and
    /// verify the complete old prefix offslot. Only this same bound metadata
    /// stream can be truncated; no payload/namespace handle is available.
    pub(crate) fn reset_stream(
        &mut self,
        expected_len: u64,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        if !self.usable || self.recovery_pending || self.stream_len != expected_len {
            return Err(invalid(Problem::Changed));
        }
        self.spend(2)?;
        self.usable = false;
        truncate::verified(self.stream, grant)?;
        self.stream_len = 0;
        self.usable = true;
        Ok(())
    }
}
