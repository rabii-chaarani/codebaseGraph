mod scalar;
mod summary;

use super::{JsonFailure, MaintenanceJsonReader, TokenKind};
use std::io::Read;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn string(&mut self, key: bool) -> Result<TokenKind, JsonFailure> {
        self.expected(b'"')?;
        let mut summary = summary::DecodedString::new();
        loop {
            let first = self.byte(true)?;
            if first == b'"' {
                return Ok(summary.into_token(key));
            }
            let mut bytes = [0; 4];
            let (len, producer_escapes) = self.string_scalar(first, &mut bytes)?;
            summary.add(&bytes[..len], producer_escapes)?;
        }
    }
}
