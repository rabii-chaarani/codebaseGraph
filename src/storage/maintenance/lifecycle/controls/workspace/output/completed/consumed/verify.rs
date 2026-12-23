use super::super::super::file::finish::readback;
use super::*;
use crate::storage::locks::{created_file_nonce, FixedControlKind, FixedFileStamp};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;
impl JsonInput {
    pub(super) fn verify_file(&self, parent: &RootedDirectory) -> Result<(), NativeError> {
        if self.binding.parent != parent.identity() {
            return Err(invalid_control_io().into());
        }
        let file = parent.open_readonly_file(self.name())?;
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::File)
            .map_err(|_| invalid_control_io())?;
        if stamp.identity() != self.binding.output
            || stamp.len() != self.len
            || created_file_nonce(&file)? != Some(self.binding.operation)
        {
            return Err(invalid_control_io().into());
        }
        readback::verify(&file, stamp, self.len, self.digest)?;
        Ok(())
    }
}
