use super::*;
pub(super) fn diagnostic_order(left: &Diagnostic, right: &Diagnostic) -> std::cmp::Ordering {
    (
        &left.source_path,
        left.line,
        &left.code,
        &left.message,
        &left.severity,
    )
        .cmp(&(
            &right.source_path,
            right.line,
            &right.code,
            &right.message,
            &right.severity,
        ))
}
