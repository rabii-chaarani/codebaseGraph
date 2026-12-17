use super::AuthoringError;
use crate::source_document::io_error_category;
use std::{io, path::Path};
impl AuthoringError {
    pub fn io(action: &str, path: &str, error: io::Error) -> Self {
        let destination = if Path::new(path).is_absolute() {
            "destination".to_owned()
        } else {
            format!("`{path}`")
        };
        Self::new(
            "invalid_request",
            format!(
                "{action} failed for {destination}: {}",
                io_error_category(&error)
            ),
        )
    }
}
