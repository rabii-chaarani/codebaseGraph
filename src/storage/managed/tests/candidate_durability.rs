use super::store;
use crate::{protocol::GraphSummary, storage::managed::inject_scoped_managed_sync_fault};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf};

const SEARCH_SUFFIXES: [&str; 6] = [
    "search.meta.json",
    "search.lexicon.bin",
    "search.postings.bin",
    "search.doc_lengths.bin",
    "search.documents.bin",
    "search.document_offsets.bin",
];

fn write_search_candidate(session: &crate::storage::managed::ManagedWriteSession) {
    fs::write(session.candidate_db_path(), b"candidate database payload").unwrap();
    let database = session.candidate_db_path();
    let mut files = Map::<String, Value>::new();
    for suffix in SEARCH_SUFFIXES {
        let path = PathBuf::from(format!("{}.{suffix}", database.display()));
        let bytes = format!("payload for {suffix}").into_bytes();
        fs::write(&path, &bytes).unwrap();
        let digest = format!("{:x}", Sha256::digest(&bytes));
        files.insert(suffix.to_string(), Value::String(digest));
    }
    fs::write(
        session.candidate_manifest_path(),
        serde_json::to_vec(&json!({ "search_backend": { "files": files } })).unwrap(),
    )
    .unwrap();
}

#[test]
fn managed_candidate_payload_sync_failure_does_not_create_ready_or_publish() {
    let (root, store) = store("candidate-payload-sync-failure");
    let mut session = store.begin_write().unwrap();
    write_search_candidate(&session);
    let candidate_root = session.candidate_db_path().parent().unwrap().to_path_buf();
    let fault = inject_scoped_managed_sync_fault(&candidate_root).unwrap();

    let error = session
        .mark_ready_with_stats(&GraphSummary::default())
        .unwrap_err();
    assert!(
        error.to_string().contains("mandatory managed sync failure"),
        "expected the candidate payload sync failure, got {error}"
    );
    drop(fault);

    assert!(!candidate_root.join("READY").exists());
    assert!(!candidate_root.join("metadata.json").exists());
    assert!(!store.layout().active_pointer_path().exists());
    drop(session);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn managed_candidate_with_all_search_payloads_can_be_sealed() {
    let (root, store) = store("candidate-all-search-payloads");
    let mut session = store.begin_write().unwrap();
    write_search_candidate(&session);
    let candidate_root = session.candidate_db_path().parent().unwrap().to_path_buf();

    session
        .mark_ready_with_stats(&GraphSummary::default())
        .unwrap();

    assert!(candidate_root.join("READY").is_file());
    assert!(candidate_root.join("metadata.json").is_file());
    for suffix in SEARCH_SUFFIXES {
        assert!(PathBuf::from(format!(
            "{}.{}",
            session.candidate_db_path().display(),
            suffix
        ))
        .is_file());
    }
    drop(session);
    fs::remove_dir_all(root).unwrap();
}
