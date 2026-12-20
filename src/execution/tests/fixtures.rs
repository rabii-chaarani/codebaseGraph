use crate::protocol::{NativeManifest, NativeSyntaxMaterializationRequest};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub(super) fn scanned_source(root: &Path, source: &str) -> (PathBuf, PathBuf) {
    let source_root = root.join("repository");
    let state_root = root.join("state");
    fs::create_dir_all(source_root.join("src")).unwrap();
    fs::create_dir_all(&state_root).unwrap();
    fs::write(source_root.join("src/lib.rs"), source).unwrap();
    (source_root, state_root)
}
pub(super) fn request(
    source_root: &Path,
    state_root: &Path,
    previous_manifest: Option<NativeManifest>,
    candidate_paths: Vec<String>,
) -> NativeSyntaxMaterializationRequest {
    let artifacts = state_root.parent().unwrap_or(state_root).join("artifacts");
    crate::protocol::test_request(
        source_root,
        state_root,
        &artifacts,
        previous_manifest,
        candidate_paths,
    )
}
