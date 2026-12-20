use serde::{Deserialize, Serialize};

/// Stable severity used across validation, builds, and transports.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    #[default]
    Info,
}

/// A safe, source-relative diagnostic suitable for public responses.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub code: String,
    pub source_path: String,
    pub line: Option<usize>,
    pub message: String,
}

mod constructors;

impl Diagnostic {
    pub(crate) fn source_order(&self, other: &Self) -> std::cmp::Ordering {
        self.source_path
            .cmp(&other.source_path)
            .then_with(|| self.line.cmp(&other.line))
            .then_with(|| self.code.cmp(&other.code))
            .then_with(|| self.message.cmp(&other.message))
            .then_with(|| self.severity.cmp(&other.severity))
    }
}

#[cfg(test)]
mod tests;
