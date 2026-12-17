use super::*;
pub(in crate::api::materialization) fn validate_configured_storage_root(
    options: &MaterializeOptions,
    identity: Option<&RepositoryIdentity>,
) -> Result<(), String> {
    let Some(identity) = identity else {
        return Ok(());
    };
    let Some(configured_storage_root) = identity.storage_root.as_deref() else {
        return Ok(());
    };
    let Some(selected_storage_root) = options.storage_root.as_deref() else {
        return Ok(());
    };
    let selected_storage_root = resolve_materialization_path(selected_storage_root)?;
    if selected_storage_root == configured_storage_root {
        return Ok(());
    }
    Err(format!(
        "materialization storage root {} does not match configured repository storage root {}",
        selected_storage_root.display(),
        configured_storage_root.display()
    ))
}
