mod array;
mod object;
mod separator;

use super::{JsonFailure, MaintenanceJsonReader, Read};
use {
    crate::storage::maintenance::collection::json::Frame,
    crate::storage::maintenance::collection::json::TokenKind,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn read_frame(&mut self) -> Result<Option<TokenKind>, JsonFailure> {
        let index = self.depth - 1;
        match self.frames[index] {
            Frame::Colon => {
                self.expected(b':')?;
                self.frames[index] = Frame::ObjectValue;
                Ok(None)
            }
            Frame::ObjectFirst | Frame::ObjectKey => self.read_object_key(index).map(Some),
            Frame::ObjectValue => {
                self.frames[index] = Frame::ObjectNext;
                self.value().map(Some)
            }
            Frame::ArrayFirst | Frame::ArrayValue => self.read_array_entry(index).map(Some),
            Frame::ObjectNext | Frame::ArrayNext => self.read_separator(index),
        }
    }
}
