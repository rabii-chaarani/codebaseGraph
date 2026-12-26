use super::super::binding::WorkspaceOutputBinding;
use super::super::name::workspace_origin_name;
use super::{WorkspaceOriginFile, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::storage::locks::file_identity;

mod receipt;

pub(in crate::storage::maintenance::lifecycle::controls) fn create_workspace_origin(
    scope: &WorkspaceOutputLease,
    binding: WorkspaceOutputBinding,
    create: bool,
) -> Result<WorkspaceOriginFile<'_>, NativeError> {
    scope.revalidate()?;
    let name = workspace_origin_name(
        &binding.scope.incarnation,
        binding.parent,
        binding.output,
        &binding.operation,
    );
    let file = if create {
        scope.origins.create_new(&name)?
    } else {
        scope.origins.open_existing(&name)?
    };
    let identity = file_identity(&file)?;
    receipt::check(&file, binding, create)?;
    Ok(WorkspaceOriginFile {
        file,
        identity,
        name,
        scope,
    })
}
