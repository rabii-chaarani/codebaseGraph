pub(crate) use envelope::codec;
mod envelope;
mod keys;
mod lookup;
mod publication;
mod transient;

pub(crate) use envelope::{ArtifactExpectations, Format};
#[cfg(test)]
pub(crate) use keys::{artifact_key, ArtifactKeyInput};
pub(crate) use publication::is_canonical_payload_conflict;
#[cfg(test)]
pub(crate) use publication::{leave_prepared_temporary_for_test, ArtifactWriteOutcome};
pub(crate) use transient::TransientPartition;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub(crate) struct ArtifactStore {
    root: PathBuf,
    // Parser workers share a store. Serialize their short publications so
    // ordinary parallel parsing does not discard optional creation receipts.
    publication: Arc<Mutex<()>>,
}

impl ArtifactStore {
    pub(crate) fn new(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            publication: Arc::new(Mutex::new(())),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests;
