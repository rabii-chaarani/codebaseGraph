use super::*;
pub(super) fn aggregate_logs(
    bundle: &mut Bundle,
    logs: &[LogSource],
    directories: &mut BTreeMap<String, DirectoryDraft>,
) {
    for log in logs {
        let (entries, diagnostics) = parse_log_entries(log);
        bundle.diagnostics.extend(diagnostics);
        for entry in entries {
            for scope in ancestor_directories(&log.scope_path) {
                if let Some(directory) = directories.get_mut(&scope) {
                    directory.log_entries.push(entry.clone());
                }
            }
        }
    }
}
