use super::{Frame, JsonFailure, MaintenanceJsonReader, Read, TokenKind};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn read_separator(
        &mut self,
        index: usize,
    ) -> Result<Option<TokenKind>, JsonFailure> {
        let object = matches!(self.frames[index], Frame::ObjectNext);
        if self.peek()? == Some(b',') {
            self.byte(true)?;
            self.frames[index] = if object {
                Frame::ObjectKey
            } else {
                Frame::ArrayValue
            };
            return Ok(None);
        }
        self.expected(if object { b'}' } else { b']' })?;
        self.depth -= 1;
        Ok(Some(if object {
            TokenKind::ObjectEnd
        } else {
            TokenKind::ArrayEnd
        }))
    }
}
