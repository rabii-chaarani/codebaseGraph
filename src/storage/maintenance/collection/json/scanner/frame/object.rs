use super::{Frame, JsonFailure, MaintenanceJsonReader, Read, TokenKind};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn read_object_key(&mut self, index: usize) -> Result<TokenKind, JsonFailure> {
        if matches!(self.frames[index], Frame::ObjectFirst) && self.peek()? == Some(b'}') {
            self.byte(true)?;
            self.depth -= 1;
            return Ok(TokenKind::ObjectEnd);
        }
        let token = self.string(true)?;
        self.frames[index] = Frame::Colon;
        Ok(token)
    }
}
