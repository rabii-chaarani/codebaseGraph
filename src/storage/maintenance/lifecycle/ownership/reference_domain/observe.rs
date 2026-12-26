use std::path::PathBuf;

use crate::error::NativeError;

use super::super::{absolute, optional_resource_identity};
use super::{revalidate, ReferenceDomain};

mod paths;
mod scope;

impl ReferenceDomain {
    pub(in crate::storage::maintenance::lifecycle::ownership) fn observe(
        artifact_root: PathBuf,
        destination_root: PathBuf,
        writer_path: PathBuf,
        reference_roots: [Option<PathBuf>; 2],
        kind: u8,
    ) -> Result<Self, NativeError> {
        let artifact_root = absolute(&artifact_root)?;
        let destination_root = absolute(&destination_root)?;
        let writer_path = absolute(&writer_path)?;
        let reference_roots = paths::absolute_roots(&reference_roots)?;
        let scope = scope::capture(kind, &destination_root, &writer_path, &reference_roots)?;
        let artifact_identity = revalidate::artifact_identity(&artifact_root)?;
        let use_identity = optional_resource_identity(&artifact_root.join(".use.lock"))?;
        Ok(Self {
            artifact_root,
            artifact_identity,
            use_identity,
            destination_root,
            writer_path,
            raw_address: None,
            reference_roots,
            scope,
        })
    }
}
