mod ascii;
mod unicode;

use std::io::Read;
use {
    crate::storage::maintenance::collection::json::JsonFailure,
    crate::storage::maintenance::collection::json::MaintenanceJsonReader,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn escaped_scalar(
        &mut self,
        bytes: &mut [u8; 4],
    ) -> Result<(usize, bool), JsonFailure> {
        let escape = self.byte(true)?;
        if escape == b'u' {
            let character = self.unicode_scalar()?;
            // Escaped Unicode cannot establish the exact producer spelling.
            return Ok((character.encode_utf8(bytes).len(), false));
        }
        let (byte, producer_escapes) = ascii::decode_escape(escape)?;
        bytes[0] = byte;
        Ok((1, producer_escapes))
    }
}
