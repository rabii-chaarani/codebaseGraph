use super::{File, ProjectionFailure, ProjectionScan};
use crate::storage::{
    maintenance_json::{JsonToken, TokenKind},
    maintenance_projection::config::project::number::number,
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
