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
mod order;
#[cfg(test)]
mod tests;
