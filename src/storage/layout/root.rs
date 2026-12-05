use crate::error::NativeError;
use crate::storage::locks::{path_identity, FileIdentity};
use std::fs;
use std::path::{Path, PathBuf};

/// Producer-only evidence that the complete reference namespace was created
/// by this operation. An existing cache or lock can never construct this token.
#[derive(Debug)]
pub(crate) struct FreshReferenceRoot {
    path: PathBuf,
    identity: FileIdentity,
}
impl FreshReferenceRoot {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }
    pub(crate) fn identity(&self) -> FileIdentity {
        // The recorded identity still matters if the path is later replaced.
        self.identity
    }
}
pub(crate) fn create_fresh_reference_root(
    path: &Path,
) -> Result<Option<FreshReferenceRoot>, NativeError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    match fs::create_dir(path) {
        Ok(()) => Ok(Some(FreshReferenceRoot {
            path: path.to_owned(),
            identity: path_identity(path)?,
        })),
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
            fs::symlink_metadata(path)?
                .is_dir()
                .then_some(None)
                .ok_or_else(|| NativeError::InvalidInput("reference_root_not_directory".into()))
        }
        Err(error) => Err(error.into()),
    }
}
