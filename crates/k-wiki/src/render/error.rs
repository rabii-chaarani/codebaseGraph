use super::*;
impl RenderError {
    pub(super) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub(super) fn io(error: std::io::Error) -> Self {
        Self::new(format!("renderer I/O failed: {error}"))
    }

    pub(super) fn serde(error: serde_json::Error) -> Self {
        Self::new(format!("renderer serialization failed: {error}"))
    }
}

impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for RenderError {}
