use super::*;
#[test]
fn severity_names() {
    assert_eq!(
        summary::severity_name(DiagnosticSeverity::Warning),
        "warning"
    );
}
