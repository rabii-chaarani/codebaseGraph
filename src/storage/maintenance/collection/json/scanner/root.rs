use super::{JsonFailure, MaintenanceJsonReader, Read};
use crate::storage::maintenance::collection::json::TokenKind;

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn read_root(&mut self) -> Result<Option<TokenKind>, JsonFailure> {
        if self.started {
            return if self.peek()?.is_none() {
                Ok(None)
            } else {
                Err(JsonFailure::Malformed)
            };
        }
        self.started = true;
        self.value().map(Some)
    }
}
