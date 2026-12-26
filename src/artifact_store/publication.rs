use super::envelope::{partition_payload_sha256, write_envelope_file_and_sync, ENVELOPE_FILE_NAME};
use super::keys::{decode_key, hex_lower, validate_artifact_key};
use super::ArtifactStore;
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use crate::storage::locks::{file_identity, path_identity, RootedDirectory};
use std::fs::File;
use std::io::Read;
use std::path::Path;

// Optional tracking errors must not change primary publication semantics.
// Tests retain the precise stage in CI's log when a receipt precondition fails.
macro_rules! trace_origin_result {
    ($stage:literal, $operation:expr) => {{
        let result = $operation;
        #[cfg(test)]
        if let Err(error) = &result {
            eprintln!("artifact origin {} failed: {error}", $stage);
        }
        result
    }};
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ArtifactWriteOutcome {
    Written,
    Reused,
}

mod commit;
mod confirm;
mod lease;
mod parent;
mod publish;
mod store;
mod validate;
use parent::publication_parent_is_current;
// Only this specific primary publication conflict permits a pipeline-local
// rebuild copy. IO, source changes and other guards propagate.
pub(crate) fn is_canonical_payload_conflict(error: &NativeError) -> bool {
    matches!(error, NativeError::InvalidInput(reason)
        if reason == "artifact_existing_payload_differs_or_unproven")
}

mod cleanup;
mod compare;
mod contents;
mod entry;
#[cfg(test)]
mod reset;
mod shape;
use cleanup::cleanup_created;
use compare::same_file_bytes;
use shape::verify_created_shape;
#[cfg(test)]
mod fixture;
#[cfg(test)]
pub(crate) use fixture::leave_prepared_temporary_for_test;
#[cfg(test)]
pub(super) type ProducerHook = Box<dyn FnMut(&str, &crate::storage::locks::RootedDirectory)>;
#[cfg(test)]
thread_local! {
    pub(super) static PRODUCER_HOOK: std::cell::RefCell<Option<ProducerHook>> =
        std::cell::RefCell::new(None);
}
#[cfg(test)]
fn producer_hook(stage: &str, directory: &crate::storage::locks::RootedDirectory) {
    PRODUCER_HOOK.with(|hook| {
        if let Some(hook) = hook.borrow_mut().as_mut() {
            hook(stage, directory);
        }
    });
}

mod attest;
mod candidate;
mod existing;
mod restore;
mod reuse;
use crate::storage::maintenance::lifecycle::controls::RootPublicationLease;
use candidate::Candidate;

mod current;
mod payload;

mod prefix;
mod prepare;
mod stage;
mod temporary;
mod verify;

#[cfg(test)]
mod tests;
