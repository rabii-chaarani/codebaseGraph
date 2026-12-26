use super::NativeError;
use std::fmt;
impl fmt::Display for NativeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NativeError::Io(error) => write!(formatter, "{error}"),
            NativeError::Json(error) => write!(formatter, "{error}"),
            NativeError::Database(message) => write!(formatter, "{message}"),
            NativeError::InvalidInput(message) => write!(formatter, "{message}"),
            NativeError::SourceChanged { path } => {
                let payload = source_change(path);
                write!(formatter, "{payload}")
            }
            NativeError::Unsupported(message) => write!(formatter, "{message}"),
        }
    }
}

impl std::error::Error for NativeError {}

pub(super) fn source_change(path: &str) -> serde_json::Value {
    serde_json::json!({"error":"source_changed","path":path})
}
