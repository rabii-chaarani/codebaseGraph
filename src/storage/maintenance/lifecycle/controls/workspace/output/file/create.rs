use super::{Sha256, WorkspaceOutputFile, WorkspaceOutputLease};
use crate::error::NativeError;
use crate::storage::locks::{file_identity, set_created_file_nonce};
use sha2::Digest;
use std::path::Path;

use super::super::creation::{binding, path};

impl WorkspaceOutputFile {
    pub(crate) fn create_new(path: &Path) -> Result<Option<Self>, NativeError> {
        let Some(scope) = WorkspaceOutputLease::acquire(path)? else {
            return Ok(None);
        };
        let Some((parent, name)) = path::resolve(path, &scope.binding)? else {
            return Ok(None);
        };
        let file = parent.create_new(name)?;
        let output = file_identity(&file)?;
        let mut operation = [0; 32];
        if getrandom::fill(&mut operation).is_err()
            || set_created_file_nonce(&file, &operation).is_err()
        {
            return Ok(None);
        }
        let binding = binding::created(&scope.binding, parent.identity(), output, operation, name);
        Ok(Some(Self {
            file,
            scope,
            parent,
            binding,
            accepted: Some(0),
            hash: Sha256::new(),
        }))
    }
}
