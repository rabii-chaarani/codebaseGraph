mod file;
mod validation;

use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};
use crate::storage::maintenance::lifecycle::ownership::ReferenceDomain;
use crate::storage::run_workspace::RunWorkspace;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
struct RunReferenceScope {
    version: u32,
    run: FileIdentity,
    domain: ReferenceDomain,
}

impl RunWorkspace {
    pub(crate) fn reference_domain(root: &Path) -> Result<Option<ReferenceDomain>, NativeError> {
        read_reference_scope(root)
    }

    #[cfg(test)]
    pub(in crate::storage::run_workspace) fn write_reference_scope(
        &self,
        domain: &ReferenceDomain,
    ) -> Result<(), NativeError> {
        self.write_metadata(
            &self.root.join(".reference-scope.json"),
            &RunReferenceScope {
                version: 1,
                run: path_identity(&self.root)?,
                domain: domain.clone(),
            },
        )
    }
}

pub(in crate::storage::run_workspace) fn read_reference_scope(
    root: &Path,
) -> Result<Option<ReferenceDomain>, NativeError> {
    let path = root.join(".reference-scope.json");
    let Some((file, identity)) = file::open_scope(&path)? else {
        return Ok(None);
    };
    let scope: RunReferenceScope = serde_json::from_reader(file)?;
    if !validation::matches_run(root, &scope)? || identity != path_identity(&path)? {
        return Ok(None);
    }
    Ok(Some(scope.domain))
}
