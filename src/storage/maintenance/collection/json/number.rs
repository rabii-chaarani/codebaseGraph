mod digits;
mod exponent;
mod integer;

use crate::storage::maintenance::collection::json::{JsonFailure, MaintenanceJsonReader};
use std::io::Read;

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
