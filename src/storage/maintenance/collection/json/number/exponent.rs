use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn exponent(&mut self) -> Result<(), JsonFailure> {
        if !matches!(self.peek()?, Some(b'e' | b'E')) {
            return Ok(());
        }
        self.byte(true)?;
        if matches!(self.peek()?, Some(b'+' | b'-')) {
            self.byte(true)?;
        }
        self.required_digits()
    }
}
