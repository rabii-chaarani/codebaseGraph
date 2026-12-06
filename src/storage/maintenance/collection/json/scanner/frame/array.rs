use super::{Frame, JsonFailure, MaintenanceJsonReader, Read, TokenKind};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn read_array_entry(&mut self, index: usize) -> Result<TokenKind, JsonFailure> {
        if matches!(self.frames[index], Frame::ArrayFirst) && self.peek()? == Some(b']') {
            self.byte(true)?;
            self.depth -= 1;
            return Ok(TokenKind::ArrayEnd);
        }
        self.frames[index] = Frame::ArrayNext;
        self.value()
    }
}
