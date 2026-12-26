use super::{ProjectionScan, ScalarProjection};
use crate::storage::maintenance::{
    collection::json::{JsonToken, TokenKind},
    inspection::projection::{config::project::scan::keys, ProjectionFailure},
};
use std::fs::File;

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
