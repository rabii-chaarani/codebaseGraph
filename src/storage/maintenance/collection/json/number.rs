mod digits;
mod exponent;
mod integer;

use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn number(&mut self) -> Result<(), JsonFailure> {
        self.integer()?;
        if self.peek()? == Some(b'.') {
            self.byte(true)?;
            self.required_digits()?;
        }
        self.exponent()
    }
}
