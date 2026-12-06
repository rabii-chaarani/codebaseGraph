use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(in crate::storage::maintenance::collection::json::number) fn digits(
        &mut self,
    ) -> Result<(), JsonFailure> {
        while matches!(self.peek()?, Some(b'0'..=b'9')) {
            self.byte(true)?;
        }
        Ok(())
    }

    pub(in crate::storage::maintenance::collection::json::number) fn required_digits(
        &mut self,
    ) -> Result<(), JsonFailure> {
        if !matches!(self.peek()?, Some(b'0'..=b'9')) {
            return Err(JsonFailure::Malformed);
        }
        self.digits()
    }
}
