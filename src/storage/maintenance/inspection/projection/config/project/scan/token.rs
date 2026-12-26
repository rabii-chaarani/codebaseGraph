use super::{File, ProjectionFailure, ProjectionScan};
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
    crate::storage::maintenance::inspection::projection::config::project::number::number,
};

impl ProjectionScan {
    pub(super) fn accept(
        &mut self,
        file: &File,
        token: JsonToken,
    ) -> Result<(), ProjectionFailure> {
        self.require_root(token.kind)?;
        let numeric = if matches!(token.kind, TokenKind::Number) {
            Some(number(file, token)?)
        } else {
            None
        };
        self.capture_field(file, token, numeric)?;
        self.advance(token.kind)
    }
}
