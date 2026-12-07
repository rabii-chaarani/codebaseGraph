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
        use {
            crate::storage::maintenance::lifecycle::origin::OriginWriter,
            crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME,
        };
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
        let prefix = match root.create_directory(prefix_name) {
            Ok(dir) => {
                root.sync_namespace()?;
                dir
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                root.open_directory(prefix_name)?
            }
            Err(error) => return Err(error.into()),
        };
        let key_bytes = decode_key(artifact_key);
        let partition_digest = partition_payload_sha256(partition)?;
        let mut nonce = [0; 32];
        getrandom::fill(&mut nonce)
            .map_err(|_| NativeError::InvalidInput("artifact_creation_nonce_unavailable".into()))?;
        let temp_name = format!(".tmp-{artifact_key}-{}", hex_lower(&nonce));
        let temp = root.create_directory(temp_name.as_bytes())?;
        let mut payload = match temp.create_new(ENVELOPE_FILE_NAME.as_bytes()) {
            Ok(file) => file,
            Err(error) => {
                let _ = root.remove_empty_directory(temp_name.as_bytes(), temp.identity());
                return Err(error.into());
            }
        };
        let payload_identity = file_identity(&payload)?;
        #[cfg(test)]
        producer_hook("created", &temp);
        let mut origin = publication.as_ref().and_then(|lease| {
            trace_origin_result!(
                "creation",
                OriginWriter::create(lease, &temp, &payload, key_bytes, true, true)
            )
            .ok()
        });
        let receipt_identity = origin.as_ref().map(OriginWriter::receipt_identity);
        if let Some(origin) = origin.as_mut() {
            let _ = trace_origin_result!("writing", origin.writing());
        }
        let prepared = (|| -> Result<(u64, [u8; 32]), NativeError> {
            let bytes = write_envelope_file_and_sync(
                &mut payload,
                artifact_key,
                &partition_digest,
                partition,
            )?;
            temp.sync_namespace()?;
            root.sync_namespace()?;
            if let Some(origin) = origin.as_mut() {
                let _ = trace_origin_result!(
                    "completion",
                    origin.complete(&temp, &payload, bytes.0, bytes.1)
                );
            }
            Ok(bytes)
        })();
        #[cfg(test)]
        producer_hook("prepared", &temp);
        let accepted = match prepared {
            Ok(accepted) => accepted,
            Err(error) => {
                cleanup_created(
                    &root,
                    &temp,
                    temp_name.as_bytes(),
                    payload_identity,
                    receipt_identity,
                );
                return Err(error);
            }
        };
        let current = (|| -> Result<(), NativeError> {
            if !publication_parent_is_current(&self.root, &root, prefix_name, &prefix)? {
                return Err(NativeError::InvalidInput(
                    "artifact_publication_parent_changed".into(),
                ));
            }
            verify_created_shape(&temp, payload_identity, receipt_identity)
        })();
        if let Err(error) = current {
            cleanup_created(
                &root,
                &temp,
                temp_name.as_bytes(),
                payload_identity,
                receipt_identity,
            );
            return Err(error);
        }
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
                let existing = (|| -> Result<ArtifactWriteOutcome, NativeError> {
                    let directory = match prefix.open_directory(artifact_key.as_bytes()) {
                        Ok(dir) => dir,
                        Err(_) => return Err(NativeError::Io(rename_error)),
                    };
                    let existing = match directory.open_readonly_file(ENVELOPE_FILE_NAME.as_bytes())
                    {
                        Ok(existing) => existing,
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                            let Some(lease) = publication.as_ref() else {
                                return Err(error.into());
                            };
                            if !crate::storage::maintenance::lifecycle::origin::observe_published_origin_without_payload(
                                lease, &root, &directory, key_bytes,
                            )? {
                                return Err(error.into());
                            }
                            // Retirement can leave this exact key directory and
                            // its old receipt behind after removing the payload.
                            // Publish only our newly created inode into the absent
                            // leaf; existing provenance and neighbors stay intact.
                            if !publication_parent_is_current(
                                &self.root,
                                &root,
                                prefix_name,
                                &prefix,
                            )? || prefix.open_directory(artifact_key.as_bytes())?.identity()
                                != directory.identity()
                            {
                                return Err(NativeError::InvalidInput(
                                    "artifact_publication_parent_changed".into(),
                                ));
                            }
                            temp.rename_file_no_replace(
                                ENVELOPE_FILE_NAME.as_bytes(),
                                &directory,
                                ENVELOPE_FILE_NAME.as_bytes(),
                                payload_identity,
                            )?;
                            if !publication_parent_is_current(
                                &self.root,
                                &root,
                                prefix_name,
                                &prefix,
                            )? || prefix.open_directory(artifact_key.as_bytes())?.identity()
                                != directory.identity()
                                || file_identity(
                                    &directory.open_readonly_file(ENVELOPE_FILE_NAME.as_bytes())?,
                                )? != payload_identity
                            {
                                return Err(NativeError::InvalidInput(
                                    "artifact_published_incarnation_changed".into(),
                                ));
                            }
                            directory.sync_namespace()?;
                            temp.sync_namespace()?;
                            // The temporary receipt binds its original directory.
                            // It cannot attest this existing directory, and any
                            // older receipt cannot attest the new payload inode.
                            return Ok(ArtifactWriteOutcome::Written);
                        }
                        Err(error) => return Err(error.into()),
                    };
                    let payload = temp.open_readonly_file(ENVELOPE_FILE_NAME.as_bytes())?;
                    if file_identity(&payload)? != payload_identity {
                        return Err(NativeError::InvalidInput(
                            "artifact_temporary_payload_changed".into(),
                        ));
                    }
                    if !same_file_bytes(&existing, &payload)? {
                        return Err(NativeError::InvalidInput(
                            "artifact_existing_payload_differs_or_unproven".into(),
                        ));
                    }
                    if prefix.open_directory(artifact_key.as_bytes())?.identity()
                        != directory.identity()
                    {
                        return Err(NativeError::InvalidInput(
                            "artifact_existing_directory_changed".into(),
                        ));
                    }
                    // A genuine fresh byte-equal producer can attest this one
                    // payload, never the existing directory or its neighbors.
                    if let Some(lease) = publication.as_ref() {
                        match directory.open_readonly_file(ORIGIN_NAME) {
                            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                                if let Ok(mut reused) = OriginWriter::create(
                                    lease, &directory, &existing, key_bytes, false, false,
                                ) {
                                    if reused.writing().is_ok()
                                        && reused
                                            .complete(&directory, &existing, accepted.0, accepted.1)
                                            .is_ok()
                                    {
                                        let _ = reused.published(lease, &directory);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    Ok(ArtifactWriteOutcome::Reused)
                })();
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

fn verify_created_shape(
    directory: &crate::storage::locks::RootedDirectory,
    payload: crate::storage::locks::FileIdentity,
    receipt: Option<crate::storage::locks::FileIdentity>,
) -> Result<(), NativeError> {
    let mut bytes = [0; 4096];
    let mut found_payload = false;
    let mut found_receipt = false;
    directory.visit_entries(&mut bytes, &mut |name| {
        let expected = if name == ENVELOPE_FILE_NAME.as_bytes() {
            found_payload = true;
            Some(payload)
        } else if name == crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME {
            found_receipt = true;
            receipt
        } else {
            None
        };
        let Some(expected) = expected else {
            return Err(std::io::ErrorKind::InvalidData.into());
        };
        let file = directory.open_readonly_file(name)?;
        if file_identity(&file)
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidData))?
            != expected
        {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(())
    })?;
    if !found_payload || found_receipt != receipt.is_some() {
        return Err(NativeError::InvalidInput(
            "artifact_created_leaf_changed".into(),
        ));
    }
    Ok(())
}

fn cleanup_created(
    root: &crate::storage::locks::RootedDirectory,
    temp: &crate::storage::locks::RootedDirectory,
    name: &[u8],
    payload: crate::storage::locks::FileIdentity,
    receipt: Option<crate::storage::locks::FileIdentity>,
) {
    let _ = temp.unlink_file(ENVELOPE_FILE_NAME.as_bytes(), payload);
    if let Some(receipt) = receipt {
        let _ = temp.unlink_file(
            crate::storage::maintenance::lifecycle::origin::ORIGIN_NAME,
            receipt,
        );
    }
    let _ = temp.sync_namespace();
    let _ = root.remove_empty_directory(name, temp.identity());
    let _ = root.sync_namespace();
}
fn same_file_bytes(existing: &File, candidate: &File) -> Result<bool, NativeError> {
    use crate::storage::locks::{FixedControlKind, FixedFileStamp};
    use std::io::{Seek, SeekFrom};
    let invalid =
        || NativeError::InvalidInput("artifact_equality_source_changed_or_aliased".into());
    let old = FixedFileStamp::capture(existing, FixedControlKind::File).map_err(|_| invalid())?;
    let new = FixedFileStamp::capture(candidate, FixedControlKind::File).map_err(|_| invalid())?;
    if old.len() != new.len() {
        return Ok(false);
    }
    let (mut left, mut right) = (existing, candidate);
    left.seek(SeekFrom::Start(0))?;
    right.seek(SeekFrom::Start(0))?;
    let mut a = [0; 8192];
    let mut b = [0; 8192];
    loop {
        let na = left.read(&mut a)?;
        let nb = right.read(&mut b)?;
        if na != nb || a[..na] != b[..nb] {
            return Ok(false);
        }
        if na == 0 {
            break;
        }
    }
    old.recheck(existing).map_err(|_| invalid())?;
    new.recheck(candidate).map_err(|_| invalid())?;
    Ok(true)
}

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
/// Fixture-only interruption after the real producer has durably prepared its
/// payload and receipt. No test constructs authority or receipt bytes.
#[cfg(test)]
pub(crate) fn leave_prepared_temporary_for_test(
    store: &ArtifactStore,
    key: &str,
    partition: &GraphPartition,
) -> Result<(), NativeError> {
    struct PreparedInterruption;
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            PRODUCER_HOOK.with(|hook| {
                hook.borrow_mut().take();
            });
        }
    }
    PRODUCER_HOOK.with(|hook| {
        assert!(
            hook.borrow().is_none(),
            "producer fixture hooks cannot nest"
        );
        *hook.borrow_mut() = Some(Box::new(|stage, _| {
            if stage == "prepared" {
                std::panic::panic_any(PreparedInterruption);
            }
        }));
    });
    let reset = Reset;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        store.store_partition(key, partition)
    }));
    drop(reset);
    match result {
        Err(payload) if payload.is::<PreparedInterruption>() => Ok(()),
        Err(payload) => std::panic::resume_unwind(payload),
        Ok(Err(error)) => Err(error),
        Ok(Ok(_)) => Err(NativeError::InvalidInput(
            "producer_preparation_fault_not_reached".into(),
        )),
    }
}
