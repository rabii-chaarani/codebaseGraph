use crate::storage::locks::FileIdentity;
use std::path::{Path, PathBuf};

pub(super) mod creation;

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
