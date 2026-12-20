mod cleanup;
mod managed;
mod request;

use super::{execute_materialization, MaterializeOptions};
use crate::protocol::NativeSyntaxMaterializationResponse;
use crate::storage::managed::GraphStorage;
use std::collections::BTreeMap;
use std::fs;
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

fn committed_artifact_fixture(managed: bool) -> (PathBuf, MaterializeOptions, PathBuf) {
    let root = unique_temp_dir(if managed { "postgc-m" } else { "postgc-d" });
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn first_version() {}\n").unwrap();
    let options = MaterializeOptions {
        source_root: Some(root.clone()),
        mode: "full".into(),
        parallel: false,
        storage_root: managed.then(|| root.join(".codebaseGraph/storage")),
        db: (!managed).then(|| root.join("output/graph.ldb")),
        manifest: (!managed).then(|| root.join("output/manifest.json")),
        ..MaterializeOptions::default()
    };
    let (request, _) = execute_materialization(&options).unwrap();
    let artifact_root = PathBuf::from(request.artifact_root);
    (root, options, artifact_root)
}

fn assert_published_graph_readable(
    options: &MaterializeOptions,
    response: &NativeSyntaxMaterializationResponse,
) {
    let database = if let Some(storage_root) = &options.storage_root {
        GraphStorage::managed(storage_root)
            .layout()
            .generation(response.active_generation.as_ref().unwrap())
            .unwrap()
            .db_path()
    } else {
        options.db.clone().unwrap()
    };
    assert!(crate::api::graph_read::count_graph_nodes(&database).unwrap() > 0);
}

#[test]
fn idle_refresh_retries_writer_contention_without_staging_a_build() {
    let (root, mut options, _) = committed_artifact_fixture(true);
    options.intent = super::MaterializationIntent::Refresh;
    options.mode = "incremental".into();
    let storage = options.storage_root.as_ref().unwrap();
    let writer = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(storage.join("writer.lock"))
        .unwrap();
    fs2::FileExt::lock_exclusive(&writer).unwrap();
    let busy = super::idle_refresh(&options, &|| false);
    drop(writer);
    let error = busy.expect_err("a busy writer must not send an idle scan into build admission");
    assert!(
        crate::api::lifecycle::is_retryable_refresh_failure(&error),
        "{error}"
    );
    let response = super::idle_refresh(&options, &|| false).unwrap().unwrap();
    assert!(response.skipped && !response.database_written);
    fs::remove_dir_all(root).unwrap();
}
