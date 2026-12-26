//! Path contracts for managed generations and explicitly configured destinations.
pub(crate) mod direct;
pub(crate) mod generation;
pub(crate) mod managed;
pub(crate) mod root;
pub(crate) mod sidecars;

pub(crate) use self::generation::managed_generation_id;
pub(crate) use self::root::creation::create_fresh_reference_root;

use self::managed::ManagedLayout;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub(crate) struct RepositoryLayout {
    state_root: PathBuf,
}

impl RepositoryLayout {
    pub(crate) fn new(state_root: impl Into<PathBuf>) -> Self {
        Self {
            state_root: state_root.into(),
        }
    }

    pub(crate) fn state_root(&self) -> &Path {
        &self.state_root
    }

    pub(crate) fn managed(&self) -> ManagedLayout {
        // The repository state root also holds non-storage configuration.
        ManagedLayout::new(self.state_root.join("storage"))
    }
}
