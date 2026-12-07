use super::{ProjectionScan, ScalarProjection};
use std::fs::File;
use {
    crate::storage::maintenance::collection::json::JsonToken,
    crate::storage::maintenance::collection::json::TokenKind,
    crate::storage::maintenance::inspection::projection::config::project::scan::keys,
    crate::storage::maintenance::inspection::projection::ProjectionFailure,
};

impl ProjectionScan {
    pub(in crate::storage::maintenance::inspection::projection::config::project::scan) fn new(
    ) -> Self {
        Self {
            fields: [ScalarProjection::Missing; 5],
            depth: 0,
            key: None,
            root: false,
        }
    }

    pub(in crate::storage::maintenance::inspection::projection::config::project::scan) fn capture_field(
        &mut self,
        file: &File,
        token: JsonToken,
        numeric: Option<serde_json::Number>,
    ) -> Result<(), ProjectionFailure> {
        if self.depth != 1 {
            return Ok(());
        }
        if let TokenKind::String {
            key: true,
            decoded_len,
            ..
        } = token.kind
        {
            self.key = keys::field(file, token, decoded_len)?;
        } else if let Some(field) = self.key.take() {
            self.fields[field.index()] = keys::scalar(token, numeric);
        }
        Ok(())
    }
}
