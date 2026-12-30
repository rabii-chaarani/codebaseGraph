use super::*;
impl CandidateReservation {
    pub(crate) fn schema_complete(&self, pin: File) -> Result<(), NativeError> {
        let current = self.root()?.open_metadata_file(binding::name(&self.path))?;
        if file_identity(&current)? != file_identity(&pin)? {
            return Err(unbound());
        }
        self.database.set(pin).map_err(|_| unbound())
    }
    /// A matching header alone cannot distinguish a copied pair from the
    /// original database. Require the same file before inspecting any bytes.
    pub(in super::super) fn matches(&self, file: &File) -> Result<bool, NativeError> {
        let original = self.database.get().ok_or_else(unbound)?;
        Ok(file_identity(original)? == file_identity(file)?)
    }
}
