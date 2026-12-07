use super::envelope::{
    load_partition_file, partition_payload_sha256, write_envelope, ArtifactExpectations,
    ARTIFACT_IO_BUFFER_BYTES,
};
use super::keys::{hex_lower, validate_artifact_key};
use crate::error::NativeError;
use crate::partition_builder::GraphPartition;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

/// An actual create_new owner for one per-run rebuild copy. It never adopts a
/// canonical cache entry or grants reference/DB/cleanup authority. Files are
/// closed between planning and staging; only fixed creator facts are retained.
pub(crate) struct TransientPartition {
    pub(super) path: PathBuf,
    parent: crate::storage::locks::FileIdentity,
    identity: crate::storage::locks::FileIdentity,
    nonce: Option<[u8; 32]>,
    stamp: Option<crate::storage::locks::FixedFileStamp>,
    key: String,
}
impl TransientPartition {
    pub(crate) fn plan_bytes<'a>(staging: &str, paths: impl Iterator<Item = &'a str>) -> u64 {
        // Owner slots, conservative path/key capacities and the extra retained
        // conflict diagnostic are reserved before parse-worker fanout.
        let fixed = (std::mem::size_of::<Option<Self>>() as u64)
            .saturating_add((staging.len() as u64).saturating_add(80).saturating_mul(2))
            .saturating_add(512);
        paths.fold(
            std::mem::size_of::<Vec<Option<Self>>>() as u64,
            |bytes, path| {
                bytes
                    .saturating_add(fixed)
                    .saturating_add((path.len() as u64).saturating_mul(2))
            },
        )
    }
    pub(crate) fn create(
        staging: &std::path::Path,
        key: &str,
        partition: &GraphPartition,
    ) -> Result<Self, NativeError> {
        use crate::process_lifecycle::FreshLifecycleFile;
        use {
            crate::storage::locks,
            crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile,
        };
        validate_artifact_key(key)?;
        let parent = locks::path_identity(staging)?;
        let mut operation = [0; 32];
        getrandom::fill(&mut operation).map_err(|_| {
            NativeError::InvalidInput("transient_artifact_nonce_unavailable".into())
        })?;
        let path = staging.join(format!(
            ".partition-fallback-{}.json",
            hex_lower(&operation)
        ));
        let fresh = FreshLifecycleFile::create(&path).map_err(NativeError::InvalidInput)?;
        let mut owner = Self {
            path: path.clone(),
            parent,
            identity: locks::file_identity(fresh.file())?,
            nonce: None,
            stamp: None,
            key: key.into(),
        };
        let mut output = WorkspaceControlFile::from_created(fresh, &path);
        owner.nonce = match &output {
            WorkspaceControlFile::Tracked(tracked) => {
                let _ =
                    crate::storage::maintenance::lifecycle::origin::record_created_workspace_control(tracked);
                Some(tracked.origin_binding().operation)
            }
            WorkspaceControlFile::Plain(fresh) => {
                match locks::set_created_file_nonce(fresh.file(), &operation) {
                    Ok(()) => {
                        if locks::created_file_nonce(fresh.file())? != Some(operation) {
                            return Err(NativeError::InvalidInput(
                                "transient_artifact_creator_changed".into(),
                            ));
                        }
                        Some(operation)
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::Unsupported => None,
                    Err(error) => return Err(error.into()),
                }
            }
        };
        let digest = partition_payload_sha256(partition)?;
        {
            let mut writer = BufWriter::with_capacity(ARTIFACT_IO_BUFFER_BYTES, &mut output);
            write_envelope(&mut writer, key, &digest, partition)?;
            writer.flush()?;
        }
        if let WorkspaceControlFile::Plain(fresh) = &output {
            owner.stamp = Some(
                locks::FixedFileStamp::capture(fresh.file(), locks::FixedControlKind::File)
                    .map_err(|_| {
                        NativeError::InvalidInput("transient_artifact_creator_changed".into())
                    })?,
            );
        }
        output.finish_created_recorded()?;
        let file = owner.open_created()?;
        owner.stamp = Some(
            locks::FixedFileStamp::capture(&file, locks::FixedControlKind::File).map_err(|_| {
                NativeError::InvalidInput("transient_artifact_creator_changed".into())
            })?,
        );
        Ok(owner)
    }
    fn open_created(&self) -> Result<File, NativeError> {
        use crate::storage::locks::{self, RootedDirectory};
        let parent = RootedDirectory::open_readonly_root(self.path.parent().unwrap(), self.parent)?;
        let file = parent.open_readonly_file(self.path.file_name().unwrap().as_encoded_bytes())?;
        if locks::file_identity(&file)? != self.identity
            || self
                .nonce
                .is_some_and(|nonce| locks::created_file_nonce(&file).ok().flatten() != Some(nonce))
        {
            return Err(NativeError::InvalidInput(
                "transient_artifact_creator_changed".into(),
            ));
        }
        if let Some(stamp) = self.stamp {
            stamp
                .recheck(&file)
                .map_err(|_| NativeError::InvalidInput("transient_artifact_changed".into()))?;
        }
        Ok(file)
    }
    pub(crate) fn load(
        &self,
        expected: &ArtifactExpectations<'_>,
    ) -> Result<GraphPartition, NativeError> {
        let file = self.open_created()?;
        let partition = load_partition_file(file, &self.key, expected)?
            .ok_or_else(|| NativeError::InvalidInput("transient_artifact_invalid".into()))?;
        drop(self.open_created()?);
        Ok(partition)
    }
}
impl Drop for TransientPartition {
    fn drop(&mut self) {
        // Replacements/aliases remain at their own paths. Never recurse or move
        // the parent or a neighbor; only the exact file we exclusively created.
        if (self.nonce.is_none() && self.stamp.is_none()) || self.open_created().is_err() {
            return;
        }
        if let Ok(parent) =
            crate::storage::locks::RootedDirectory::open(self.path.parent().unwrap(), self.parent)
        {
            let _ = parent.unlink_file(
                self.path.file_name().unwrap().as_encoded_bytes(),
                self.identity,
            );
            let _ = parent.sync_namespace();
        }
    }
}
