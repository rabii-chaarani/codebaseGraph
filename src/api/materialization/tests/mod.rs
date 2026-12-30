mod request;

use crate::protocol::NativeSyntaxMaterializationResponse;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn unique_temp_dir(prefix: &str) -> PathBuf {
    // Ownership fixtures need a real parent; macOS TMPDIR can start at /var.
    std::env::temp_dir().canonicalize().unwrap().join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ))
}

pub(in crate::api) fn empty_test_response() -> NativeSyntaxMaterializationResponse {
    NativeSyntaxMaterializationResponse::skipped(
        BTreeMap::new(),
        crate::protocol::ManifestDiff {
            added: Vec::new(),
            modified: Vec::new(),
            unchanged: Vec::new(),
            deleted: Vec::new(),
            force_rebuild: false,
        },
        Vec::new(),
        Vec::new(),
        BTreeMap::new(),
    )
}
