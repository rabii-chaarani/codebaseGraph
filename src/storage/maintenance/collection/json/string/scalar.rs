mod escape;
mod utf8;

use crate::storage::maintenance::collection::json::{JsonFailure, MaintenanceJsonReader};
use std::io::Read;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn string_scalar(
        &mut self,
        first: u8,
        bytes: &mut [u8; 4],
    ) -> Result<(usize, bool), JsonFailure> {
        match first {
            0..=31 => Err(JsonFailure::Malformed),
            b'\\' => self.escaped_scalar(bytes),
            0x20..=0x7f => {
                bytes[0] = first;
                Ok((1, true))
            }
            _ => self.utf8_scalar(first, bytes).map(|len| (len, true)),
        }
    }
}
