use super::AuthoringError;
use std::fmt;
impl AuthoringError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn invalid_request(message: impl Into<String>) -> Self {
        Self::new("invalid_request", message)
    }

    pub fn invalid_frontmatter(message: impl Into<String>) -> Self {
        Self::new("invalid_frontmatter", message)
    }

    pub fn write_conflict(path: &str) -> Self {
        Self::new(
            "write_conflict",
            format!("concept `{path}` changed after it was read"),
        )
    }
}
impl fmt::Display for AuthoringError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for AuthoringError {}
