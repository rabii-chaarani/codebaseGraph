use super::{model::Bundle, BundleSummary, Value, WikiApiError};
impl From<&Bundle> for BundleSummary {
    fn from(bundle: &Bundle) -> Self {
        Self {
            id: bundle.id.clone(),
            title: bundle.title.clone(),
            okf_version: bundle.okf_version.clone(),
            concept_count: bundle.concepts.len(),
            directory_count: bundle.directories.len(),
        }
    }
}

impl WikiApiError {
    pub fn new(code: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            details: None,
            retryable: false,
        }
    }

    pub fn details(mut self, details: Value) -> Self {
        self.details = Some(details);
        self
    }

    pub fn retryable(mut self, retryable: bool) -> Self {
        self.retryable = retryable;
        self
    }
}

impl std::fmt::Display for WikiApiError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.code, self.message)
    }
}

impl std::error::Error for WikiApiError {}
