use super::*;
pub(super) fn update_heading(
    heading: &str,
    current_date: &mut Option<String>,
    current_category: &mut String,
) {
    if is_iso_date(heading) {
        *current_date = Some(heading.to_string());
        *current_category = "update".to_string();
    } else if current_date.is_some() {
        *current_category = heading.to_string();
    }
}
pub(super) fn log_entry(
    log: &LogSource,
    date: String,
    current_category: &str,
    text: String,
) -> LogEntry {
    LogEntry {
        scope_path: log.scope_path.clone(),
        date,
        category: current_category.to_owned(),
        text: text.clone(),
        links: extract_all_hrefs(&text),
    }
}
pub(super) fn missing_date(log: &LogSource, index: usize) -> Diagnostic {
    Diagnostic::warning(
        "invalid_log_entry",
        log.source_path.clone(),
        Some(index + 1),
        "log entries must appear under an ISO date heading",
    )
}
