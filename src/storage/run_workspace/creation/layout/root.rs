use crate::error::NativeError;
use crate::storage::layout::{
    generation::managed_generation_id,
    root::{create_fresh_reference_root, FreshReferenceRoot},
};
use std::{fs, path::Path};

pub(super) fn create_unique_run_root(
    runs_root: &Path,
) -> Result<(String, FreshReferenceRoot), NativeError> {
    fs::create_dir_all(runs_root)?;
    let run_id = managed_generation_id();
    let root = runs_root.join(format!("run-{run_id}"));
    let fresh = create_fresh_reference_root(&root)?
        .ok_or_else(|| NativeError::InvalidInput("run root already exists".into()))?;
    Ok((run_id, fresh))
}
