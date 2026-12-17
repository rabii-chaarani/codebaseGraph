use super::*;

pub(super) fn summary(result: &ValidationResponse) -> String {
    let errors = result
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity == DiagnosticSeverity::Error)
        .count();
    let mut text = format!(
        "{} ({} diagnostics, {errors} errors)",
        if result.accepted {
            "bundle accepted"
        } else {
            "bundle rejected"
        },
        result.diagnostics.len()
    );
    for diagnostic in &result.diagnostics {
        let severity = severity_name(diagnostic.severity);
        let location = match diagnostic.line {
            Some(line) => format!("{}:{line}", diagnostic.source_path),
            None => diagnostic.source_path.clone(),
        };
        text.push_str(&format!(
            "\n{severity} {} ({location}): {}",
            diagnostic.code, diagnostic.message
        ));
    }
    text
}
pub(super) fn severity_name(severity: DiagnosticSeverity) -> &'static str {
    match severity {
        DiagnosticSeverity::Error => "error",
        DiagnosticSeverity::Warning => "warning",
        DiagnosticSeverity::Info => "info",
    }
}
