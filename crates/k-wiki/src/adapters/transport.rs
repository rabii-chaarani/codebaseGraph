use super::*;
impl TransportPayload {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            structured: Value::Null,
            exit_code: 0,
        }
    }

    pub fn structured(text: impl Into<String>, structured: Value) -> Self {
        Self {
            text: text.into(),
            structured,
            exit_code: 0,
        }
    }

    pub fn with_exit_code(mut self, exit_code: i32) -> Self {
        self.exit_code = exit_code;
        self
    }
}

impl TransportError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
            retryable: false,
        }
    }

    pub fn with_details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }
}

impl From<crate::api::WikiApiError> for TransportError {
    fn from(error: crate::api::WikiApiError) -> Self {
        Self {
            code: error.code,
            message: error.message,
            details: error.details,
            retryable: error.retryable,
        }
    }
}
