use super::*;
use crate::partition_builder::GraphPartition;
use crate::protocol::ManifestEntry;
use crate::syntax_materializer::{GraphEdgeRow, GraphNodeRow};
use std::collections::BTreeMap;
use std::io::{Seek, SeekFrom, Write};
struct TestFile {
    path: std::path::PathBuf,
    file: Option<File>,
}
impl TestFile {
    fn new(bytes: &[u8]) -> Self {
        static SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let seq = SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cleanup-validation-source-{}-{nonce}-{seq}",
            std::process::id()
        ));
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        file.write_all(bytes).unwrap();
        file.sync_all().unwrap();
        Self {
            path,
            file: Some(file),
        }
    }
}
impl Drop for TestFile {
    fn drop(&mut self) {
        drop(self.file.take());
        let _ = std::fs::remove_file(&self.path);
    }
}
fn node(id: &str, kind: &str) -> GraphNodeRow {
    GraphNodeRow {
        id: id.into(),
        table: kind.into(),
        label: "label".into(),
        kind: "definition".into(),
        language: "rust".into(),
        grammar_version: None,
        path: "src/lib.rs".into(),
        qualified_name: id.into(),
        scope_id: "scope".into(),
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        tree_sitter_node_type: "identifier".into(),
        capture_name: "capture".into(),
        summary: "summary".into(),
        metadata: serde_json::json!({"z":1,"a":["text",null]}),
    }
}
fn edge(id: &str, kind: &str, confidence: f64) -> GraphEdgeRow {
    GraphEdgeRow {
        id: id.into(),
        edge_type: kind.into(),
        source_id: "n1".into(),
        target_id: "n2".into(),
        kind: "reference".into(),
        confidence,
        field_name: None,
        child_index: None,
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        metadata: serde_json::json!({"z":true,"a":false}),
    }
}
fn partition(nodes: Vec<GraphNodeRow>, edges: Vec<GraphEdgeRow>) -> GraphPartition {
    let mut node_ids: Vec<_> = nodes.iter().map(|r| r.id.clone()).collect();
    node_ids.sort();
    let mut edge_ids: Vec<_> = edges.iter().map(|r| r.id.clone()).collect();
    edge_ids.sort();
    let entry = ManifestEntry {
        path: "src/lib.rs".into(),
        content_hash: "hash".into(),
        language: "rust".into(),
        partition_id: crate::hash::partition_id("src/lib.rs"),
        artifact_key: Some("a".repeat(64)),
        node_ids,
        edge_ids,
        node_types: nodes
            .iter()
            .map(|r| (r.id.clone(), r.table.clone()))
            .collect::<BTreeMap<_, _>>(),
        edge_types: edges
            .iter()
            .map(|r| (r.id.clone(), r.edge_type.clone()))
            .collect::<BTreeMap<_, _>>(),
        node_count: nodes.len(),
        edge_count: edges.len(),
        materialized_at: "stamp".into(),
    };
    GraphPartition {
        entry,
        nodes,
        edges,
    }
}
fn envelope(partition: &GraphPartition) -> Vec<u8> {
    #[derive(serde::Serialize)]
    struct Envelope<'a> {
        format_version: u64,
        artifact_key: &'a str,
        partition_payload_sha256: String,
        partition: &'a GraphPartition,
    }
    let checksum = Sha256::digest(serde_json::to_vec(partition).unwrap());
    serde_json::to_vec_pretty(&Envelope {
        format_version: 2,
        artifact_key: partition.entry.artifact_key.as_deref().unwrap(),
        partition_payload_sha256: checksum.iter().map(|b| format!("{b:02x}")).collect(),
        partition,
    })
    .unwrap()
}
fn facts(input: &[u8], memory: &CleanupMemory) -> Result<ArtifactFacts, ValidationIssue> {
    scan_artifact(input, memory, &mut |_| Ok(()))
}
fn joined(partition: &GraphPartition, capacity: usize, force: bool) -> bool {
    let bytes = envelope(partition);
    let memory = CleanupMemory::new(131072).unwrap();
    join_inner(
        &ArtifactEvents {
            source: bytes.as_slice(),
        },
        &memory,
        capacity,
        force,
    )
    .is_ok()
}

#[test]
fn dc_validation_exact_join_matches_raw_rows_duplicates_last_wins_and_extras() {
    let p = partition(
        vec![node("same", "Old"), node("z", "Z"), node("same", "New")],
        vec![edge("same-edge", "Old", 0.5), edge("same-edge", "New", 1.0)],
    );
    assert!(p.validate_raw_rows().is_ok());
    for forced in [false, true] {
        for capacity in [1, 2, 32] {
            assert!(joined(&p, capacity, forced));
            let mut bad = p.clone();
            bad.entry
                .node_types
                .insert("map-only".into(), "Foreign".into());
            assert!(bad.validate_raw_rows().is_err());
            assert!(!joined(&bad, capacity, forced));
            let mut bad = p.clone();
            bad.entry.node_ids.pop();
            assert!(!joined(&bad, capacity, forced));
            let mut bad = p.clone();
            bad.entry.node_ids.push("zz-array-only".into());
            bad.entry.node_ids.sort();
            assert!(!joined(&bad, capacity, forced));
            let mut bad = p.clone();
            bad.entry.node_types.insert("same".into(), "Old".into());
            assert!(!joined(&bad, capacity, forced));
            let mut bad = p.clone();
            bad.entry
                .edge_types
                .insert("edge-map-only".into(), "Unknown".into());
            assert!(!joined(&bad, capacity, forced));
        }
    }
}
#[test]
fn dc_validation_oracle_schema_hash_numeric_and_nonfinite() {
    let memory = CleanupMemory::new(131072).unwrap();
    for confidence in [
        0.5,
        1.0,
        -0.0,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        0.9966544878724393,
    ] {
        let p = partition(vec![node("n", "N")], vec![edge("e", "E", confidence)]);
        assert!(p.validate_raw_rows().is_ok());
        let bytes = envelope(&p);
        let f = facts(&bytes, &memory).unwrap();
        assert!(f.producer_tokens);
        assert!(wire_checksum_matches(bytes.as_slice(), &f, &memory).unwrap());
        assert_eq!(f.typed_numbers, confidence.is_finite());
        let literal = serde_json::to_vec(&confidence).unwrap();
        let oracle = number_facts(&literal, NumberKind::F64, &memory).unwrap();
        assert_eq!(f.stable_numbers, oracle.stable);
    }
    let typed = number_facts(b"0.9966544878724393", NumberKind::F64, &memory).unwrap();
    let value = number_facts(b"0.9966544878724393", NumberKind::Value, &memory).unwrap();
    let parsed: f64 = serde_json::from_slice(b"0.9966544878724393").unwrap();
    let serialized = serde_json::to_string(&parsed).unwrap();
    eprintln!(
        "pinned scalar oracle: {serialized}; bits={:x}",
        parsed.to_bits()
    );
    assert!(typed.typed && value.typed);
    assert_eq!(typed.stable, serialized == "0.9966544878724393");
    assert_eq!(typed.stable, value.stable);
    assert!(
        !typed.stable,
        "pinned default parser feature drift must be reviewed"
    );
}
#[test]
fn dc_validation_control_escape_oracle_and_unbounded_strings() {
    let memory = CleanupMemory::new(131072).unwrap();
    for value in 0u8..=31 {
        let text = String::from_utf8(vec![value]).unwrap();
        let bytes = serde_json::to_vec(&text).unwrap();
        assert!(producer_string(
            bytes.as_slice(),
            Span {
                start: 0,
                end: bytes.len() as u64
            }
        )
        .unwrap());
    }
    for text in ["é😀\u{2028}\u{2029}", "\"\\/", ""] {
        let bytes = serde_json::to_vec(text).unwrap();
        assert!(producer_string(
            bytes.as_slice(),
            Span {
                start: 0,
                end: bytes.len() as u64
            }
        )
        .unwrap());
    }
    for bytes in [br#""\u0061""#.as_slice(), br#""\/""#, br#""\u000A""#] {
        assert!(!producer_string(
            bytes,
            Span {
                start: 0,
                end: bytes.len() as u64
            }
        )
        .unwrap());
    }
    let mut p = partition(vec![node("long", "N")], vec![]);
    p.nodes[0].summary = "é".repeat(100_000);
    let bytes = envelope(&p);
    let before = memory.used();
    let f = facts(&bytes, &memory).unwrap();
    assert!(f.producer_tokens && f.stable_numbers);
    join_raw_rows(
        &ArtifactEvents {
            source: bytes.as_slice(),
        },
        &memory,
        8,
    )
    .unwrap();
    assert_eq!(memory.used(), before);
    assert!(memory.peak() < 131072);
}
#[test]
fn dc_validation_metadata_duplicate_keys_and_preserved_order() {
    let memory = CleanupMemory::new(131072).unwrap();
    let p = partition(vec![node("n", "N")], vec![]);
    let bytes = envelope(&p);
    let f = facts(&bytes, &memory).unwrap();
    assert!(f.producer_tokens);
    let text = String::from_utf8(bytes).unwrap();
    let altered = text.replacen("\"z\": 1", "\"z\": 1, \"z\": 2", 1);
    assert_ne!(text, altered);
    assert!(join_raw_rows(
        &ArtifactEvents {
            source: altered.as_bytes()
        },
        &memory,
        1
    )
    .is_err());
}
#[test]
fn dc_validation_actual_runtime_map_oracle_and_order_fact() {
    let mut map = serde_json::Map::new();
    map.insert("z".into(), serde_json::Value::Null);
    map.insert("a".into(), serde_json::Value::Null);
    let actual = serde_json::to_string(&map).unwrap();
    eprintln!("actual ROOT serde_json Map serialization: {actual}");
    assert_eq!(
        actual, r#"{"a":null,"z":null}"#,
        "runtime dependency feature drift needs explicit review"
    );
    let memory = CleanupMemory::new(131072).unwrap();
    let mut p = partition(vec![node("n", "N")], vec![]);
    p.nodes[0].metadata = serde_json::json!({"a":1,"z":2});
    let text = String::from_utf8(envelope(&p)).unwrap();
    assert!(
        facts(text.as_bytes(), &memory)
            .unwrap()
            .metadata_keys_sorted
    );
    let start = text.find("\"metadata\": {").unwrap();
    let end = start + text[start..].find('}').unwrap() + 1;
    let mut unsorted = text.clone();
    unsorted.replace_range(start..end, "\"metadata\": {\"z\":2,\"a\":1}");
    let f = facts(unsorted.as_bytes(), &memory).unwrap();
    assert!(!f.metadata_keys_sorted);
    assert!(f.stable_numbers);
    assert!(!wire_checksum_matches(unsorted.as_bytes(), &f, &memory).unwrap());
}
#[test]
fn dc_validation_hash_prefix_replay_and_capacity_one_collision_progress() {
    let p = partition(
        (0..64).map(|i| node(&format!("n{i:03}"), "N")).collect(),
        vec![],
    );
    let bytes = envelope(&p);
    let memory = CleanupMemory::new(131072).unwrap();
    let stats = join_raw_rows(
        &ArtifactEvents {
            source: bytes.as_slice(),
        },
        &memory,
        16,
    )
    .unwrap();
    assert!(stats.passes > 1);
    let small = partition(vec![node("a", "A"), node("b", "B")], vec![]);
    let bytes = envelope(&small);
    let stats = join_inner(
        &ArtifactEvents {
            source: bytes.as_slice(),
        },
        &memory,
        1,
        true,
    )
    .unwrap();
    assert!(stats.collision_batches >= 2);
    assert!(stats.passes < 1000);
    assert!(join_raw_rows(
        &ArtifactEvents {
            source: bytes.as_slice()
        },
        &memory,
        0
    )
    .is_err());
}
#[test]
fn dc_validation_partition_id_streaming_oracle_and_schema_rejects() {
    for len in [0, 1, 55, 56, 63, 64, 65, 127, 4097] {
        let path = "é".repeat(len);
        let id = crate::hash::partition_id(&path);
        let a = serde_json::to_vec(&path).unwrap();
        let b = serde_json::to_vec(&id).unwrap();
        let mut source = a.clone();
        let first = Span {
            start: 0,
            end: a.len() as u64,
        };
        let second = Span {
            start: source.len() as u64,
            end: (source.len() + b.len()) as u64,
        };
        source.extend(b);
        assert!(partition_id_matches(source.as_slice(), first, second).unwrap());
    }
    let memory = CleanupMemory::new(131072).unwrap();
    let mut p = partition(vec![], vec![]);
    p.entry.partition_id = "bad".into();
    assert!(p.validate_raw_rows().is_err());
    assert!(facts(&envelope(&p), &memory).is_err());
    let p = partition(vec![], vec![]);
    let mut bytes = envelope(&p);
    bytes.extend_from_slice(b"null");
    assert!(facts(&bytes, &memory).is_err());
}
#[test]
fn dc_validation_metadata_value_numeric_uses_same_oracle() {
    let memory = CleanupMemory::new(131072).unwrap();
    let mut p = partition(vec![node("n", "N")], vec![]);
    p.nodes[0].metadata = serde_json::json!({"value":0.9966544878724393});
    let bytes = envelope(&p);
    let f = facts(&bytes, &memory).unwrap();
    let token = serde_json::to_vec(&p.nodes[0].metadata["value"]).unwrap();
    assert_eq!(
        f.stable_numbers,
        number_facts(&token, NumberKind::Value, &memory)
            .unwrap()
            .stable
    );
    assert!(!f.stable_numbers);
}
#[test]
fn dc_validation_full_typed_loader_depth_oracle() {
    #[derive(serde::Deserialize)]
    struct Envelope {
        format_version: u64,
        artifact_key: String,
        partition_payload_sha256: String,
        partition: GraphPartition,
    }
    let memory = CleanupMemory::new(131072).unwrap();
    let mut accepted = 0;
    let mut rejected = 0;
    for depth in [120, 121, 122, 123, 124, 125, 126, 127, 128] {
        let mut value = serde_json::Value::Null;
        for _ in 0..depth {
            value = serde_json::Value::Array(vec![value]);
        }
        let mut p = partition(vec![node("n", "N")], vec![]);
        p.nodes[0].metadata = value;
        let bytes = envelope(&p);
        let typed = serde_json::from_slice::<Envelope>(&bytes);
        assert_eq!(
            facts(&bytes, &memory).is_ok(),
            typed.is_ok(),
            "metadata depth {depth}"
        );
        if let Ok(typed) = typed {
            assert_eq!(typed.format_version, 2);
            assert_eq!(typed.artifact_key, "a".repeat(64));
            assert_eq!(typed.partition_payload_sha256.len(), 64);
            assert!(typed.partition.validate_raw_rows().is_ok());
            accepted += 1;
        } else {
            rejected += 1;
        }
    }
    assert!(accepted > 0 && rejected > 0);
}
#[test]
fn dc_validation_borrowed_fd_position_and_exact_bounded_reads() {
    let mut fixture = TestFile::new(b"0123456789abcdef");
    let memory = CleanupMemory::new(4096).unwrap();
    fixture
        .file
        .as_mut()
        .unwrap()
        .seek(SeekFrom::Start(3))
        .unwrap();
    {
        let source = BorrowedFileSource::new(fixture.file.as_mut().unwrap(), &memory).unwrap();
        let mut bytes = [0u8; 4];
        assert_eq!(source.len(), 16);
        assert_eq!(source.read_at(7, &mut bytes).unwrap(), 4);
        assert_eq!(&bytes, b"789a");
        assert_eq!(
            source.read_at(17, &mut bytes),
            Err(ValidationIssue::InvalidSpan)
        );
    }
    #[cfg(unix)]
    assert_eq!(fixture.file.as_mut().unwrap().stream_position().unwrap(), 3);
    #[cfg(windows)]
    assert_eq!(
        fixture.file.as_mut().unwrap().stream_position().unwrap(),
        11
    );
}
#[test]
fn dc_validation_borrowed_fd_schema_replay_without_payload_copy() {
    let p = partition(vec![node("n", "N")], vec![edge("e", "E", 0.5)]);
    let bytes = envelope(&p);
    let mut fixture = TestFile::new(&bytes);
    let memory = CleanupMemory::new(131072).unwrap();
    let before = memory.used();
    {
        let source = BorrowedFileSource::new(fixture.file.as_mut().unwrap(), &memory).unwrap();
        let f = facts_from_source(&source, &memory).unwrap();
        assert!(f.stable_numbers && f.metadata_keys_sorted);
        assert!(wire_checksum_matches(&source, &f, &memory).unwrap());
        join_raw_rows(&ArtifactEvents { source: &source }, &memory, 8).unwrap();
    }
    assert_eq!(memory.used(), before);
    assert_eq!(std::fs::read(&fixture.path).unwrap(), bytes);
}
fn facts_from_source<S: ByteSource + ?Sized>(
    source: &S,
    memory: &CleanupMemory,
) -> Result<ArtifactFacts, ValidationIssue> {
    scan_artifact(source, memory, &mut |_| Ok(()))
}
#[test]
fn dc_validation_cross_source_exact_unicode_long_strings_and_memory() {
    let memory = CleanupMemory::new(16384).unwrap();
    let left = br#""\uD83D\uDE00\n""#;
    let right = "\"😀\\n\"".as_bytes();
    let span = |n: usize| Span {
        start: 0,
        end: n as u64,
    };
    assert_eq!(
        compare_decoded_spans(
            left.as_slice(),
            span(left.len()),
            right,
            span(right.len()),
            &memory
        )
        .unwrap(),
        Ordering::Equal
    );
    let a = serde_json::to_vec(&format!("{}a", "é".repeat(100_000))).unwrap();
    let b = serde_json::to_vec(&format!("{}b", "é".repeat(100_000))).unwrap();
    let floor = memory.used();
    assert_eq!(
        compare_decoded_spans(
            a.as_slice(),
            span(a.len()),
            b.as_slice(),
            span(b.len()),
            &memory
        )
        .unwrap(),
        Ordering::Less
    );
    assert_eq!(memory.used(), floor);
    assert!(memory.peak() < 16384);
    let small = CleanupMemory::new(64).unwrap();
    let used = small.used();
    assert!(compare_decoded_spans(
        left.as_slice(),
        span(left.len()),
        right,
        span(right.len()),
        &small
    )
    .is_err());
    assert_eq!(small.used(), used);
}
#[test]
fn dc_validation_native_json_stream_keys_hash_unicode_nul_and_suffixes() {
    let memory = CleanupMemory::new(4096).unwrap();
    let floor = memory.used();
    let span = |bytes: &[u8]| Span {
        start: 0,
        end: bytes.len() as u64,
    };
    for text in [
        String::new(),
        "a\0é😀".to_owned(),
        format!("{}😀\0é", "x".repeat(255)),
        "é".repeat(100_000),
    ] {
        let native = text.as_bytes();
        let json = serde_json::to_vec(&text).unwrap();
        assert_eq!(
            compare_native_json(native, span(native), json.as_slice(), span(&json), &memory),
            Ok(Ordering::Equal)
        );
        let a = key_stream_hash(native, span(native), KeyEncoding::NativeUtf8, 7, &memory).unwrap();
        assert_eq!(
            a,
            key_stream_hash(
                json.as_slice(),
                span(&json),
                KeyEncoding::JsonDecoded,
                7,
                &memory
            )
            .unwrap()
        );
        assert_ne!(
            a,
            key_stream_hash(native, span(native), KeyEncoding::NativeUtf8, 8, &memory).unwrap()
        );
    }
    let json = br#""b""#;
    for native in [
        b"a\xff".as_slice(),
        b"a\xc0\x80".as_slice(),
        b"a\xed\xa0\x80".as_slice(),
        b"a\xf4\x90\x80\x80".as_slice(),
        b"a\xe2\x82".as_slice(),
    ] {
        assert!(
            compare_native_json(native, span(native), json.as_slice(), span(json), &memory)
                .is_err()
        );
        assert!(
            key_stream_hash(native, span(native), KeyEncoding::NativeUtf8, 7, &memory).is_err()
        );
    }
    let native = b"a";
    let malformed = br#""b\q""#;
    assert!(compare_native_json(
        native.as_slice(),
        span(native),
        malformed.as_slice(),
        span(malformed),
        &memory
    )
    .is_err());
    assert_eq!(
        compare_native_json(
            b"azzz".as_slice(),
            span(b"azzz"),
            br#""baaa""#.as_slice(),
            span(br#""baaa""#),
            &memory
        ),
        Ok(Ordering::Less)
    );
    assert_eq!(memory.used(), floor);
    let small = CleanupMemory::new(64).unwrap();
    assert!(compare_native_json(
        native.as_slice(),
        span(native),
        json.as_slice(),
        span(json),
        &small
    )
    .is_err());
}
#[test]
fn dc_validation_cross_source_propagates_late_read_failure_after_ordering() {
    struct LateFailure<'a>(&'a [u8]);
    impl ByteSource for LateFailure<'_> {
        fn len(&self) -> u64 {
            self.0.len() as u64
        }
        fn read_at(&self, offset: u64, output: &mut [u8]) -> Result<usize, ValidationIssue> {
            if offset >= 256 {
                return Err(ValidationIssue::Io(io::ErrorKind::PermissionDenied));
            }
            self.0.read_at(offset, output)
        }
    }
    let memory = CleanupMemory::new(4096).unwrap();
    let bytes = serde_json::to_vec(&format!("a{}", "x".repeat(512))).unwrap();
    let failing = LateFailure(&bytes);
    let long = Span {
        start: 0,
        end: bytes.len() as u64,
    };
    let short = Span { start: 0, end: 3 };
    assert_eq!(
        compare_decoded_spans(&failing, long, br#""b""#.as_slice(), short, &memory),
        Err(ValidationIssue::Io(io::ErrorKind::PermissionDenied))
    );
    assert_eq!(
        compare_decoded_spans(br#""b""#.as_slice(), short, &failing, long, &memory),
        Err(ValidationIssue::Io(io::ErrorKind::PermissionDenied))
    );
}
#[test]
fn dc_validation_cross_source_rejects_invalid_utf8_and_incomplete_spans() {
    let memory = CleanupMemory::new(4096).unwrap();
    let invalid = b"\"\xff\"";
    let span = Span { start: 0, end: 3 };
    assert!(
        compare_decoded_spans(invalid.as_slice(), span, invalid.as_slice(), span, &memory).is_err()
    );
    let valid = br#""a""#;
    assert!(compare_decoded_spans(
        valid.as_slice(),
        Span { start: 0, end: 2 },
        valid.as_slice(),
        span,
        &memory
    )
    .is_err());
}
#[test]
fn dc_validation_cross_source_validates_suffixes_after_first_difference() {
    let memory = CleanupMemory::new(4096).unwrap();
    let floor = memory.used();
    let span = |s: &[u8]| Span {
        start: 0,
        end: s.len() as u64,
    };
    for (left, right, error) in [
        (
            b"\"a\xff\"".as_slice(),
            b"\"b\"".as_slice(),
            ValidationIssue::NonProducer,
        ),
        (
            b"\"a".as_slice(),
            b"\"b\"".as_slice(),
            ValidationIssue::InvalidSpan,
        ),
        (
            b"\"a\"trailing".as_slice(),
            b"\"b\"".as_slice(),
            ValidationIssue::InvalidSpan,
        ),
        (
            b"\"\"".as_slice(),
            b"\"a\xff\"".as_slice(),
            ValidationIssue::NonProducer,
        ),
        (
            br#""a\q""#.as_slice(),
            br#""b""#.as_slice(),
            ValidationIssue::NonProducer,
        ),
        (
            b"\"a\x01\"".as_slice(),
            br#""b""#.as_slice(),
            ValidationIssue::NonProducer,
        ),
        (
            br#""a\uD800""#.as_slice(),
            br#""b""#.as_slice(),
            ValidationIssue::NonProducer,
        ),
    ] {
        assert_eq!(
            compare_decoded_spans(left, span(left), right, span(right), &memory),
            Err(error)
        );
        assert_eq!(
            compare_decoded_spans(right, span(right), left, span(left), &memory),
            Err(error)
        );
    }
    for (left, right, expected) in [
        (
            br#""azzz""#.as_slice(),
            br#""baaa""#.as_slice(),
            Ordering::Less,
        ),
        (
            br#""azzz""#.as_slice(),
            br#""a""#.as_slice(),
            Ordering::Greater,
        ),
        (br#""""#.as_slice(), br#""a""#.as_slice(), Ordering::Less),
    ] {
        assert_eq!(
            compare_decoded_spans(left, span(left), right, span(right), &memory).unwrap(),
            expected
        );
    }
    assert_eq!(memory.used(), floor);
}
#[test]
fn dc_validation_sparse_lookup_work_and_forced_collision_probe() {
    let memory = CleanupMemory::new(4 * 1024 * 1024).unwrap();
    let p = partition(
        (0..64).map(|i| node(&format!("n{i:03}"), "N")).collect(),
        vec![],
    );
    let bytes = envelope(&p);
    let started = std::time::Instant::now();
    let stats = join_raw_rows(
        &ArtifactEvents {
            source: bytes.as_slice(),
        },
        &memory,
        16384,
    )
    .unwrap();
    eprintln!(
        "normal join bytes={} capacity=16384 passes={} events={} lookup_probes={} elapsed_us={}",
        bytes.len(),
        stats.passes,
        stats.events,
        stats.lookup_probes,
        started.elapsed().as_micros()
    );
    assert_eq!(stats.passes, 1);
    assert!(
        stats.lookup_probes < stats.events * 3,
        "a missing key must stop at the first empty slot, not scan all16384 slots"
    );
    assert!(memory.peak() < 4 * 1024 * 1024);
    let small = partition(
        vec![node("a", "A"), node("b", "B"), node("a", "Latest")],
        vec![],
    );
    let bytes = envelope(&small);
    let stats = join_inner(
        &ArtifactEvents {
            source: bytes.as_slice(),
        },
        &memory,
        1,
        true,
    )
    .unwrap();
    eprintln!(
        "forced collision passes={} events={} probes={} batches={}",
        stats.passes, stats.events, stats.lookup_probes, stats.collision_batches
    );
    assert!(stats.collision_batches > 0);
    assert!(stats.lookup_probes > 0);
    assert!(small.validate_raw_rows().is_ok());
    let mut extra = small.clone();
    extra
        .entry
        .node_types
        .insert("map-only-extra".into(), "N".into());
    assert!(!joined(&extra, 1, true));
}

#[test]
fn dc_validation_artifact_schema_rejects_duplicate_format_version() {
    let memory = CleanupMemory::new(65536).unwrap();
    let wire = envelope(&partition(vec![node("n1", "Function")], vec![]));
    let mut ignore = |_| Ok(());
    assert!(scan_artifact(wire.as_slice(), &memory, &mut ignore).is_ok());
    let wire = String::from_utf8(wire).unwrap();
    let body = wire.strip_prefix('{').unwrap();
    let duplicate = format!(r#"{{"format_version":2,{body}"#);
    assert_ne!(duplicate, wire);
    assert!(matches!(
        scan_artifact(duplicate.as_bytes(), &memory, &mut ignore),
        Err(ValidationIssue::NonProducer)
    ));
}
