use crate::storage::maintenance::collection::json::{JsonFailure, MaintenanceJsonReader};
use std::io::Read;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(in crate::storage::maintenance::collection::json) fn whitespace(
        &mut self,
    ) -> Result<(), JsonFailure> {
        while matches!(self.peek()?, Some(b' ' | b'\n' | b'\r' | b'\t')) {
            self.byte(false)?;
        }
        Ok(())
    }
    pub(in crate::storage::maintenance::collection::json) fn expected(
        &mut self,
        byte: u8,
    ) -> Result<(), JsonFailure> {
        if self.byte(true)? == byte {
            Ok(())
        } else {
            Err(JsonFailure::Malformed)
        }
    }
}
