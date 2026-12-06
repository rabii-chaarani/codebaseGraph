use super::{JsonFailure, MaintenanceJsonReader, Read, TokenKind};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn literal(&mut self, first: u8) -> Result<TokenKind, JsonFailure> {
        let (spelling, token): (&[u8], _) = match first {
            b't' => (b"true", TokenKind::Bool(true)),
            b'f' => (b"false", TokenKind::Bool(false)),
            b'n' => (b"null", TokenKind::Null),
            _ => return Err(JsonFailure::Malformed),
        };
        for byte in spelling {
            self.expected(*byte)?;
        }
        Ok(token)
    }
}
