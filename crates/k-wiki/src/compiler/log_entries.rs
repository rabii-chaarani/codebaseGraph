use super::*;
pub(super) fn parse_log_entries(log: &LogSource) -> (Vec<LogEntry>, Vec<Diagnostic>) {
    let lines = log.body_markdown.lines().collect::<Vec<_>>();
    let mut entries = Vec::new();
    let mut diagnostics = Vec::new();
    let mut current_date = Option::<String>::None;
    let mut current_category = "update".to_string();
    let mut index = 0usize;
    while index < lines.len() {
        let line = lines[index].trim();
        if let Some((_, heading)) = parse_heading_line(line) {
            update_heading(heading, &mut current_date, &mut current_category);
            index += 1;
            continue;
        }
        if let Some((_, text, consumed)) = parse_list_item(&lines, index) {
            if let Some(date) = current_date.clone() {
                entries.push(log_entry(log, date, &current_category, text));
            } else {
                diagnostics.push(missing_date(log, index));
            }
            index += consumed;
            continue;
        }
        index += 1;
    }
    (entries, diagnostics)
}
