use super::super::domain;
use super::{WorkspaceBinding, WorkspaceStartupBinding};
use crate::error::NativeError;
use crate::storage::locks::file_identity;
use crate::storage::maintenance::lifecycle::controls::WORKSPACE_DOMAIN_NAME;
use std::fs::File;
use std::path::Path;

mod record;

impl WorkspaceStartupBinding {
    /// Find the closest registered workspace before acquiring its startup gate.
    pub(crate) fn discover(workspace: &Path) -> Result<Option<Self>, NativeError> {
        for root in workspace.ancestors() {
            let Some(read) = record::read(root)? else {
                continue;
            };
            let Some(scope) = read.scope else {
                return Ok(None);
            };
            return bind(root, read.file, scope);
        }
        Ok(None)
    }
}

fn bind(
    root: &Path,
    file: File,
    scope: WorkspaceBinding,
) -> Result<Option<WorkspaceStartupBinding>, NativeError> {
    let path = root.join(std::str::from_utf8(WORKSPACE_DOMAIN_NAME).unwrap());
    let domain_file = File::open(path)?;
    let Some(domain) = domain::read(domain_file)? else {
        return Ok(None);
    };
    let binding = WorkspaceStartupBinding::new(root, &domain, scope, file_identity(&file)?);
    binding.check_building()?;
    Ok(Some(binding))
}
