use super::{invalid_control_io, slot, NativeError, RootPublicationLease, PAYLOAD_BYTES};

impl RootPublicationLease<'_, '_> {
    /// Read the committed fixed payload after checking the live lease.
    pub(crate) fn read_primary_control(
        &self,
        output: &mut [u8; PAYLOAD_BYTES],
    ) -> Result<usize, NativeError> {
        if !self.revalidate_existing()? {
            return Err(invalid_control_io().into());
        }
        slot::copy_payload(self, output)
    }
}
