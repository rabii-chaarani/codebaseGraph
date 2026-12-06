use super::{FreshLifecycleFile, WorkspaceControlFile, WorkspaceCreatedControl};
use sha2::{Digest, Sha256};
use std::cell::Cell;
use std::path::Path;

mod scope;

impl WorkspaceControlFile {
    pub(crate) fn from_created(fresh: FreshLifecycleFile, final_path: &Path) -> Self {
        match scope::prepare(&fresh, final_path) {
            Ok(Some(tracking)) => Self::Tracked(WorkspaceCreatedControl {
                fresh,
                intended: tracking.intended,
                binding: tracking.binding,
                accepted: Some(0),
                hash: Sha256::new(),
                receipt: Cell::new(None),
                scope: tracking.scope,
            }),
            _ => Self::Plain(fresh),
        }
    }
}
