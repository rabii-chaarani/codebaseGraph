use super::super::super::{binding::parent, domain};
use super::{ReferenceMutation, RootedDirectory};
use crate::error::NativeError;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceBinding,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_DOMAIN_NAME,
};

pub(super) fn begin(
    directory: &RootedDirectory,
    scope: &WorkspaceBinding,
) -> Result<Option<ReferenceMutation<'static>>, NativeError> {
    let file = directory.open_readonly_file(WORKSPACE_DOMAIN_NAME)?;
    let Some(domain) = domain::read(file)? else {
        return Ok(None);
    };
    let mutation = ReferenceMutation::begin_in_domain(&domain)?;
    let Some(parent) = mutation.artifact_root_producer_capability()? else {
        return Ok(None);
    };
    if !parent::matches(scope, &parent) {
        return Ok(None);
    }
    Ok(Some(mutation))
}
