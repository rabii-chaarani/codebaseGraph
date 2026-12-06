mod container;
mod literal;

use super::{JsonFailure, MaintenanceJsonReader, TokenKind};
use std::io::Read;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn value(&mut self) -> Result<TokenKind, JsonFailure> {
        match self.peek()?.ok_or(JsonFailure::Malformed)? {
            b'{' | b'[' => self.begin_container(),
            b'"' => self.string(false),
            b'-' | b'0'..=b'9' => self.number().map(|()| TokenKind::Number),
            first => self.literal(first),
        }
    }
}
