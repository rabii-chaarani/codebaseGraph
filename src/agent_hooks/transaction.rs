use super::*;

pub(super) fn apply(
    plan: &[Change],
    config: &Path,
    previous: Option<&[u8]>,
    clients: &[AgentHookClient],
    install: bool,
) -> Result<(), String> {
    write(plan)
        .and_then(|()| update_ownership(config, clients, install))
        .map_err(|error| rollback(plan, config, previous, error))
}
fn write(plan: &[Change]) -> Result<(), String> {
    for change in plan {
        if let Some(value) = &change.rendered {
            write_json(&change.path, value)?;
        }
    }
    Ok(())
}
fn rollback(plan: &[Change], config: &Path, previous: Option<&[u8]>, error: String) -> String {
    let errors = plan
        .iter()
        .map(|change| restore_file(&change.path, change.previous.as_deref()))
        .chain(std::iter::once_with(|| restore_file(config, previous)))
        .filter_map(Result::err)
        .collect::<Vec<_>>();
    if errors.is_empty() {
        error
    } else {
        format!("{error}; rollback failed: {}", errors.join("; "))
    }
}
