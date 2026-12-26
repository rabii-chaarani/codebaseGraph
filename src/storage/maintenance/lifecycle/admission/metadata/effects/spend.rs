use super::super::super::AdmissionError;
use super::PrivateMetadataMutation;

impl PrivateMetadataMutation<'_> {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) fn spend(
        &mut self,
        count: usize,
    ) -> Result<(), AdmissionError> {
        self.remaining_effects =
            self.remaining_effects
                .checked_sub(count)
                .ok_or(AdmissionError::Grant(
                    crate::storage::maintenance::collection::budget::GrantExhausted::Entries,
                ))?;
        Ok(())
    }
}
