use super::{Diagnostic, DiagnosticSeverity};
impl Diagnostic {
    pub fn error(
        code: impl Into<String>,
        source_path: impl Into<String>,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self::with_severity(DiagnosticSeverity::Error, code, source_path, line, message)
    }
    pub fn warning(
        code: impl Into<String>,
        source_path: impl Into<String>,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self::with_severity(
            DiagnosticSeverity::Warning,
            code,
            source_path,
            line,
            message,
        )
    }
    pub(super) fn with_severity(
        severity: DiagnosticSeverity,
        code: impl Into<String>,
        source_path: impl Into<String>,
        line: Option<usize>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity,
            code: code.into(),
            source_path: source_path.into(),
            line,
            message: message.into(),
        }
    }
}
