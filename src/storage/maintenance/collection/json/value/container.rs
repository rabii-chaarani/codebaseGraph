use super::{JsonFailure, MaintenanceJsonReader, Read, TokenKind};
use {
    crate::storage::maintenance::collection::json::Frame,
    crate::storage::maintenance::collection::json::MAX_CONTAINERS,
};

impl<R: Read> MaintenanceJsonReader<R> {
    pub(super) fn begin_container(&mut self) -> Result<TokenKind, JsonFailure> {
        if self.depth == MAX_CONTAINERS {
            return Err(JsonFailure::LoaderDepthExceeded);
        }
        let (frame, token) = if self.byte(true)? == b'{' {
            (Frame::ObjectFirst, TokenKind::ObjectStart)
        } else {
            (Frame::ArrayFirst, TokenKind::ArrayStart)
        };
        self.frames[self.depth] = frame;
        self.depth += 1;
        Ok(token)
    }
}
