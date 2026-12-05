use super::output::{ConnectorSink, JsonTableSink, CONNECTOR_HEADER};
use super::records::{ConnectorRecord, EndpointSide};
use super::workspace::RunWorkspace;
use super::StagingAccumulator;
use crate::staging_writer::files::{
    create_staging_directory, finish_output, write_csv_field, StagingOutputFile,
};
use crate::staging_writer::spill::{encode_output, SpillMetrics};
use serde::Serialize;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, serde::Deserialize)]
struct OutputRow {
    id: String,
}

#[test]
fn unregistered_preexisting_output_preserves_plain_write_behavior_without_adoption() {
    let root = temp_root("untracked-existing-output");
    let path = root.join("caller-owned.csv");
    fs::write(&path, b"previous caller bytes").unwrap();
    let output = StagingOutputFile::create(&path).unwrap();
    assert!(matches!(&output, StagingOutputFile::Plain(_)));
    let mut buffered = BufWriter::new(output);
    buffered.write_all(b"new accepted bytes").unwrap();
    finish_output(buffered).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"new accepted bytes");
    assert_eq!(
        fs::read_dir(&root).unwrap().count(),
        1,
        "unknown output gained origin metadata"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn registered_spool_drop_preserves_unreceipted_injected_child_for_terminal_collection() {
    let root = temp_root("registered-spool-retention");
    let store = crate::storage::managed::GraphStorage::managed(root.join("storage"));
    let session = store.begin_write().unwrap();
    assert!(
        session.phase_owner_scope().is_some(),
        "real fresh run was not registered"
    );
    let spool = session
        .staging_root()
        .unwrap()
        .join(".runs-retention-probe");
    create_staging_directory(&spool).unwrap();
    let child = spool.join("injected-unknown");
    fs::write(&child, b"must remain untouched").unwrap();
    drop(RunWorkspace::new(spool));
    assert_eq!(fs::read(&child).unwrap(), b"must remain untouched");
    session.abort(None).unwrap();
    assert_eq!(fs::read(&child).unwrap(), b"must remain untouched");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn legacy_staging_gate_survives_finish_and_result_clones_until_loader_owner_drops() {
    use crate::storage::locks::{try_open_existing_locked, LockMode};
    let root = temp_root("legacy-staging-result-lifetime");
    let state = root.join(".codebaseGraph");
    fs::create_dir(&state).unwrap();
    let staging = state.join("native-staging");
    let accumulator =
        StagingAccumulator::with_limits(staging.to_str().unwrap(), 4096, 4096).unwrap();
    let gate = state.join(".legacy-staging.use.lock");
    assert!(try_open_existing_locked(&gate, LockMode::Exclusive)
        .unwrap()
        .is_none());
    let result = accumulator.finish().unwrap();
    assert!(
        try_open_existing_locked(&gate, LockMode::Exclusive)
            .unwrap()
            .is_none(),
        "finish released source admission before the returned CSV paths were consumed"
    );
    let clone = result.clone();
    drop(result);
    assert!(try_open_existing_locked(&gate, LockMode::Exclusive)
        .unwrap()
        .is_none());
    drop(clone);
    assert!(
        try_open_existing_locked(&gate, LockMode::Exclusive)
            .unwrap()
            .is_some(),
        "last internal loader owner failed to release the actual source gate"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn json_output_rotates_at_the_byte_limit() {
    let root = temp_root("json-chunks");
    let row = OutputRow {
        id: "x".repeat(128),
    };
    let encoded_len = serde_json::to_vec(&row).unwrap().len();
    let chunk_limit = encoded_len + 3;
    let mut sink = JsonTableSink::new(&root, chunk_limit, SpillMetrics::default());

    sink.push("Symbol", &row).unwrap();
    sink.push("Symbol", &row).unwrap();
    let (statements, rows) = sink.finish().unwrap();

    assert_eq!(rows, 2);
    assert_eq!(statements.len(), 2);
    assert!(root.join("symbol.json").is_file());
    assert!(root.join("symbol__000001.json").is_file());
    assert!(fs::metadata(root.join("symbol.json")).unwrap().len() <= chunk_limit as u64);
    assert!(
        fs::metadata(root.join("symbol__000001.json"))
            .unwrap()
            .len()
            <= chunk_limit as u64
    );
}

#[test]
fn json_chunk_can_hold_two_rows_at_the_exact_byte_limit() {
    let root = temp_root("json-exact-two-row-chunk");
    let row = OutputRow {
        id: "naïve,\"line\n".to_string(),
    };
    let encoded = serde_json::to_vec(&row).unwrap();
    let chunk_limit = encoded.len() * 2 + b"[,]\n".len();
    let mut sink = JsonTableSink::new(&root, chunk_limit, SpillMetrics::default());

    sink.push("Symbol", &row).unwrap();
    sink.push("Symbol", &row).unwrap();
    let (statements, rows) = sink.finish().unwrap();

    assert_eq!(rows, 2);
    assert_eq!(statements.len(), 1);
    let bytes = fs::read(root.join("symbol.json")).unwrap();
    assert_eq!(bytes.len(), chunk_limit);
    let decoded: Vec<OutputRow> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(decoded.len(), 2);
    assert!(decoded.iter().all(|decoded| decoded.id == row.id));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn final_output_limits_include_json_framing_and_csv_header() {
    let root = temp_root("exact-output-boundaries");
    let json_row = OutputRow {
        id: "naïve,\"line\n".to_string(),
    };
    let json_row_bytes = serde_json::to_vec(&json_row).unwrap().len();
    let json_limit = json_row_bytes + 3;
    let mut json = JsonTableSink::new(&root, json_limit, SpillMetrics::default());
    json.push("Symbol", &json_row).unwrap();
    let (statements, rows) = json.finish().unwrap();
    assert_eq!(rows, 1);
    assert_eq!(statements.len(), 1);
    assert_eq!(
        fs::read(root.join("symbol.json")).unwrap().len(),
        json_limit
    );

    let connector = ConnectorRecord {
        relation: "Contains".to_string(),
        side: EndpointSide::Source,
        from_type: "File".to_string(),
        to_type: "Contains".to_string(),
        from_id: "naïve,\"source\n".to_string(),
        to_id: "edge:one".to_string(),
        role: "source".to_string(),
    };
    let encoded = encode_output(|writer| {
        write_csv_field(writer, &connector.from_id)?;
        writer.write_all(b",")?;
        write_csv_field(writer, &connector.to_id)?;
        writer.write_all(b",")?;
        write_csv_field(writer, &connector.role)?;
        writer.write_all(b"\r\n")
    })
    .unwrap();
    let csv_limit = CONNECTOR_HEADER.len() + encoded.len();
    let mut csv = ConnectorSink::new(&root, csv_limit, SpillMetrics::default());
    csv.push(&connector).unwrap();
    let (statements, rows) = csv.finish().unwrap();
    assert_eq!(rows, 1);
    assert_eq!(statements.len(), 1);
    let csv_path = root.join("from_contains__file__contains.csv");
    assert_eq!(fs::read(csv_path).unwrap().len(), csv_limit);
}

#[test]
fn oversized_rows_use_individual_chunks_without_rejection() {
    let root = temp_root("oversized-output");
    let row = OutputRow {
        id: "x".repeat(512),
    };
    let mut json = JsonTableSink::new(&root, 64, SpillMetrics::default());
    json.push("Symbol", &row).unwrap();
    json.push("Symbol", &row).unwrap();
    let (statements, rows) = json.finish().unwrap();
    assert_eq!(rows, 2);
    assert_eq!(statements.len(), 2);
    for file in ["symbol.json", "symbol__000001.json"] {
        let decoded: Vec<OutputRow> =
            serde_json::from_slice(&fs::read(root.join(file)).unwrap()).unwrap();
        assert_eq!(decoded.len(), 1);
        assert_eq!(decoded[0].id, row.id);
    }
    let connector = ConnectorRecord {
        relation: "Contains".into(),
        side: EndpointSide::Source,
        from_type: "File".into(),
        to_type: "Contains".into(),
        from_id: "naïve,\"source\n".repeat(64),
        to_id: "edge:one".into(),
        role: "source".into(),
    };
    let mut csv = ConnectorSink::new(&root, 64, SpillMetrics::default());
    csv.push(&connector).unwrap();
    csv.push(&connector).unwrap();
    let (statements, rows) = csv.finish().unwrap();
    assert_eq!(rows, 2);
    assert_eq!(statements.len(), 2);
    for file in [
        "from_contains__file__contains.csv",
        "from_contains__file__contains__000001.csv",
    ] {
        let contents = fs::read(root.join(file)).unwrap();
        assert!(contents.starts_with(CONNECTOR_HEADER));
        assert!(contents.len() > 64);
    }
}

fn temp_root(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "codebase_graph_output_{name}_{}_{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&root).unwrap();
    root
}
