pub(super) fn valid_backup_name(candidate_name: Option<&str>, repo_name: &str) -> bool {
    let Some(candidate_name) = candidate_name else {
        return false;
    };
    let prefix = format!("{repo_name}.codebaseGraph.reinstall-backup");
    if candidate_name == prefix {
        return true;
    }
    candidate_name
        .strip_prefix(&(prefix + "-"))
        .is_some_and(|suffix| !suffix.is_empty() && suffix.chars().all(|ch| ch.is_ascii_digit()))
}
