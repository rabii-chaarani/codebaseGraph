pub(super) fn reported(action: &str, dry_run: bool) -> &str {
    if dry_run && action == "removed" {
        "dry_run"
    } else {
        action
    }
}
