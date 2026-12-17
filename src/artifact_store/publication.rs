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

impl ArtifactStore {
    pub(crate) fn store_partition(
        &self,
        artifact_key: &str,
        partition: &GraphPartition,
    ) -> Result<ArtifactWriteOutcome, NativeError> {
        validate_artifact_key(artifact_key)?;
        let _publication = self
            .publication
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // Hold actual root/use and reference activity through every producer
        // write, publication, equality check and exact-created-leaf cleanup.
        let mutation =
            crate::storage::maintenance::lifecycle::ownership::ReferenceMutation::begin_producing(
                &self.root,
            )?;
        partition
            .validate_raw_rows()
            .map_err(NativeError::InvalidInput)?;
        if partition.entry.artifact_key.as_deref() != Some(artifact_key) {
            return Err(NativeError::InvalidInput(format!(
                "partition artifact key does not match store key for {}",
                partition.entry.path
            )));
        }
        use crate::storage::maintenance::lifecycle::controls::try_begin_root_publication;
        use crate::storage::maintenance::lifecycle::origin::OriginWriter;
        let root = RootedDirectory::open(&self.root, path_identity(&self.root)?)?;
        let mut capability =
            trace_origin_result!("capability", mutation.artifact_root_producer_capability())
                .unwrap_or(None);
        #[cfg(test)]
        if capability.is_none() {
            eprintln!(
                "artifact origin capability unavailable: {:?}",
                mutation.pending_reason()
            );
        }
        // Tracking is optional. Primary no-replace/equality semantics and actual
        // anchored transport are identical when controls are missing or busy.
        let publication = match capability.as_mut() {
            Some(cap) => trace_origin_result!("publication lease", try_begin_root_publication(cap))
                .unwrap_or(None),
            None => None,
        };
        #[cfg(test)]
        if publication.is_none() {
            eprintln!("artifact origin publication lease unavailable");
        }
        let prefix_name = &artifact_key.as_bytes()[..2];

        let prefix = prefix::open(&root, prefix_name)?;
        let staged = stage::create(&root, artifact_key, partition, publication.as_ref())?;
        let stage::Staged {
            temp,
            temp_name,
            payload,
            mut origin,
            payload_identity,
            receipt_identity,
            prepared,
        } = staged;
        let accepted = prepared
            .and_then(|bytes| {
                verify::current(&self.root, &root, prefix_name, &prefix)?;
                verify_created_shape(&temp, payload_identity, receipt_identity)?;
                Ok(bytes)
            })
            .inspect_err(|_| {
                cleanup_created(
                    &root,
                    &temp,
                    temp_name.as_bytes(),
                    payload_identity,
                    receipt_identity,
                )
            })?;
        // Windows cannot rename a directory containing open child files. Keep
        // real root/publication ownership and the pinned directory, while the
        // consumed creator supplies the only possible receipt continuation.
        let origin_publication = origin.take().and_then(OriginWriter::into_publication);
        drop(payload);
        match root.rename_directory_no_replace(
            temp_name.as_bytes(),
            &prefix,
            artifact_key.as_bytes(),
            temp.identity(),
        ) {
            Ok(()) => {
                #[cfg(test)]
                producer_hook("published", &temp);
                if !publication_parent_is_current(&self.root, &root, prefix_name, &prefix)?
                    || prefix.open_directory(artifact_key.as_bytes())?.identity() != temp.identity()
                {
                    return Err(NativeError::InvalidInput(
                        "artifact_published_incarnation_changed".into(),
                    ));
                }
                verify_created_shape(&temp, payload_identity, receipt_identity)?;
                // A real publication durability error remains a primary error;
                // optional origin completion never changes an accepted result.
                prefix.sync_namespace()?;
                root.sync_namespace()?;
                if let Some(lease) = publication.as_ref() {
                    if let Some(origin) = origin_publication {
                        let _ = trace_origin_result!("publication", origin.published(lease, &temp));
                    }
                }
                Ok(ArtifactWriteOutcome::Written)
            }
            Err(rename_error) => {
                let existing = Candidate {
                    root_path: &self.root,
                    root: &root,
                    prefix: &prefix,
                    key: artifact_key,
                    temp: &temp,
                    payload_identity,
                    accepted,
                }
                .existing(rename_error, publication.as_ref());
                cleanup_created(
                    &root,
                    &temp,
                    temp_name.as_bytes(),
                    payload_identity,
                    receipt_identity,
                );
                existing
            }
        }
    }
}

fn publication_parent_is_current(
    root_path: &Path,
    root: &RootedDirectory,
    prefix_name: &[u8],
    prefix: &RootedDirectory,
) -> Result<bool, NativeError> {
    Ok(path_identity(root_path)? == root.identity()
        && root.open_directory(prefix_name)?.identity() == prefix.identity())
}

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

#[cfg(test)]
#[test]
fn comparison_rewinds_before_reading() {
    let mut left = std::io::Cursor::new(b"ab");
    let mut right = std::io::Cursor::new(b"cb");
    left.set_position(2);
    right.set_position(2);
    assert!(!contents::equal_contents(left, right).unwrap());
}
#[cfg(test)]
#[test]
fn only_a_missing_receipt_permits_attestation() {
    assert!(attest::absent(Err(std::io::ErrorKind::NotFound.into())));
    assert!(!attest::absent(Err(
        std::io::ErrorKind::PermissionDenied.into()
    )));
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
#[cfg(test)]
#[test]
fn temporary_name_includes_key_and_nonce() {
    assert_eq!(
        temporary::name("ab", &[255; 32]),
        format!(".tmp-ab-{}", "ff".repeat(32))
    );
}

mod prefix;
mod prepare;
mod stage;
mod temporary;
mod verify;
