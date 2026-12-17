use super::*;
#[test]
fn warnings_and_errors_keep_identical_source_fields() {
    let mut warning = Diagnostic::warning("missing", "index.md", Some(42), "missing index");
    assert_eq!(warning.severity, DiagnosticSeverity::Warning);
    warning.severity = DiagnosticSeverity::Error;
    assert_eq!(
        warning,
        Diagnostic::error("missing", "index.md", Some(42), "missing index")
    );
    assert_eq!(
        warning,
        Diagnostic::with_severity(
            DiagnosticSeverity::Error,
            "missing",
            "index.md",
            Some(42),
            "missing index"
        )
    );
}
