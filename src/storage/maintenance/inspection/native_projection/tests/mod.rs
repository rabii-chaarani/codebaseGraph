use super::*;

mod selected_replay;

fn header() -> Vec<u8> {
    let mut bytes = vec![0; 3 * PAGE_BYTES as usize];
    bytes[..4].copy_from_slice(b"LBUG");
    bytes[4..12].copy_from_slice(&43u64.to_le_bytes());
    for (at, value) in [(12, 1u32), (16, 1), (20, 2), (24, 1), (45, 3)] {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes[28..44].copy_from_slice(&[0x55; 16]);
    bytes[44] = 2;
    bytes
}
#[test]
fn dc_native_header43_exact_layout_ranges_and_account() {
    let memory = CleanupMemory::new(4096).unwrap();
    let floor = memory.used();
    let bytes = header();
    let facts = scan_native_header43(bytes.as_slice(), &memory).unwrap();
    assert_eq!(facts.catalog, NativePageRange { start: 1, count: 1 });
    assert_eq!(facts.metadata, NativePageRange { start: 2, count: 1 });
    assert_eq!(facts.database_id, [0x55; 16]);
    assert_eq!(facts.data_file_pages, 3);
    assert_eq!(memory.used(), floor);
    let small = CleanupMemory::new(64).unwrap();
    assert!(matches!(
        scan_native_header43(bytes.as_slice(), &small),
        Err(NativeUnknown::Source(ValidationIssue::Resource(_)))
    ));
}
#[test]
fn dc_native_header43_truncation_sentinel_tail_and_range_rejections() {
    let memory = CleanupMemory::new(4096).unwrap();
    let bytes = header();
    for n in 0..HEADER_BYTES {
        assert_eq!(
            scan_native_header43(&bytes[..n], &memory),
            Err(NativeUnknown::Truncated)
        );
    }
    for (at, value) in [
        (12, u32::MAX),
        (16, 0),
        (16, u32::MAX),
        (20, 3),
        (24, 2),
        (45, 4),
    ] {
        let mut invalid = bytes.clone();
        invalid[at..at + 4].copy_from_slice(&value.to_le_bytes());
        assert_eq!(
            scan_native_header43(invalid.as_slice(), &memory),
            Err(NativeUnknown::InvalidRange)
        );
    }
    let mut empty = bytes.clone();
    for at in [12, 20] {
        empty[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        empty[at + 4..at + 8].fill(0);
    }
    assert!(scan_native_header43(empty.as_slice(), &memory).is_ok());
    for at in [0, 4, 44] {
        let mut invalid = bytes.clone();
        invalid[at] ^= 1;
        assert_eq!(
            scan_native_header43(invalid.as_slice(), &memory),
            Err(NativeUnknown::UnsupportedLayout)
        );
    }
    assert_eq!(
        scan_native_header43(&bytes[..bytes.len() - 1], &memory),
        Err(NativeUnknown::UnsupportedLayout)
    );
}
#[test]
fn dc_native_header43_short_reads_and_inconsistent_sources() {
    struct Short<'a> {
        bytes: &'a [u8],
        stop: usize,
    }
    impl ByteSource for Short<'_> {
        fn len(&self) -> u64 {
            self.bytes.len() as u64
        }
        fn read_at(&self, offset: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
            let at = offset as usize;
            if at >= self.stop {
                return Ok(0);
            }
            let n = out.len().min(3).min(self.stop - at);
            out[..n].copy_from_slice(&self.bytes[at..at + n]);
            Ok(n)
        }
    }
    let memory = CleanupMemory::new(4096).unwrap();
    let bytes = header();
    assert!(scan_native_header43(
        &Short {
            bytes: &bytes,
            stop: 49
        },
        &memory
    )
    .is_ok());
    for stop in 0..49 {
        assert_eq!(
            scan_native_header43(
                &Short {
                    bytes: &bytes,
                    stop
                },
                &memory
            ),
            Err(NativeUnknown::Truncated)
        );
    }
}
fn put64(bytes: &mut Vec<u8>, value: u64) {
    bytes.extend(value.to_le_bytes());
}
fn put32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend(value.to_le_bytes());
}
fn put_text(bytes: &mut Vec<u8>, text: &str) {
    put64(bytes, text.len() as u64);
    bytes.extend(text.as_bytes());
}
fn null_literal(bytes: &mut Vec<u8>, logical: u8, physical: u8) {
    bytes.push(70);
    put_text(bytes, "");
    put_text(bytes, "NULL");
    put64(bytes, 0);
    bytes.extend([logical, physical, 0, 1]);
    put32(bytes, 0);
    match physical {
        0 => {}
        1 | 9 => bytes.push(0),
        7 => bytes.extend([0x7f; 4]),
        2 | 6 | 11 => bytes.extend([0x7f; 8]),
        14 => bytes.extend([0x7f; 16]),
        20 | 21 => put_text(bytes, ""),
        _ => unreachable!(),
    }
}
fn catalog_fixture() -> Vec<u8> {
    catalog_with_tables(&[])
}

fn catalog_with_tables(selected: &[(&str, [&str; 5])]) -> Vec<u8> {
    let mut bytes = Vec::new();
    put64(&mut bytes, PROFILE_TABLES as u64);
    put64(&mut bytes, PROFILE_TABLES as u64);
    for id in 0..PROFILE_TABLES as u64 {
        if let Some((name, fields)) = selected.get(id as usize) {
            put_node(&mut bytes, id, name, fields);
        } else {
            put_node(&mut bytes, id, &format!("Table{id}"), &["id"]);
        }
    }
    for set in 1..10 {
        if set == 3 {
            put64(&mut bytes, 1);
            put64(&mut bytes, 1);
            bytes.push(41);
            put_text(&mut bytes, "JSON");
            put64(&mut bytes, 0);
            bytes.push(0);
            bytes.extend([60, 21, 0]);
        } else {
            put64(&mut bytes, 0);
            put64(&mut bytes, 0);
        }
    }
    bytes
}

fn put_node(bytes: &mut Vec<u8>, id: u64, name: &str, fields: &[&str]) {
    bytes.push(0);
    put_text(bytes, name);
    put64(bytes, id);
    bytes.push(0);
    put_text(bytes, "");
    let count = fields.len() as u32;
    put32(bytes, count);
    put32(bytes, count);
    put64(bytes, u64::from(count));
    for (slot, field) in fields.iter().enumerate() {
        put32(bytes, slot as u32);
        put_text(bytes, field);
        let (logical, physical) = if *field == "metadata" {
            (60, 21)
        } else {
            (50, 20)
        };
        bytes.extend([logical, physical, 0]);
        null_literal(bytes, logical, physical);
    }
    put64(bytes, u64::from(count));
    for slot in 0..count {
        put32(bytes, slot);
        put32(bytes, slot);
    }
    put_text(bytes, "id");
    put64(bytes, 0);
    put_text(bytes, "");
    bytes.push(0);
}
fn wrap_catalog(catalog: &[u8], metadata: &[u8]) -> Vec<u8> {
    let cp = (catalog.len() as u64).div_ceil(PAGE_BYTES) as u32;
    let mp = (metadata.len() as u64).div_ceil(PAGE_BYTES) as u32;
    let mut bytes = vec![0; (1 + cp + mp) as usize * PAGE_BYTES as usize];
    bytes[..4].copy_from_slice(b"LBUG");
    bytes[4..12].copy_from_slice(&43u64.to_le_bytes());
    for (at, value) in [
        (12, 1),
        (16, cp),
        (20, if mp == 0 { u32::MAX } else { 1 + cp }),
        (24, mp),
        (45, 1 + cp + mp),
    ] {
        bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }
    bytes[44] = 2;
    bytes[PAGE_BYTES as usize..PAGE_BYTES as usize + catalog.len()].copy_from_slice(catalog);
    if mp > 0 {
        let at = (1 + cp) as usize * PAGE_BYTES as usize;
        bytes[at..at + metadata.len()].copy_from_slice(metadata);
    }
    bytes
}
#[test]
fn dc_native_catalog_typed_nulls_builtin_json_and_explicit_source_floor() {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let catalog = catalog_fixture();
    let bytes = wrap_catalog(&catalog, &[]);
    let _source_floor = memory.reserve(bytes.capacity()).unwrap();
    let baseline = memory.used();
    let mut properties = 0;
    let facts = trace_native_catalog43(bytes.as_slice(), &memory, &mut |event| {
        if let NativeCatalogEvent::Property { default, .. } = event {
            assert_eq!(default, NativeDefaultFacts::Null);
            properties += 1;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(facts.tables, 112);
    assert_eq!(properties, 112);
    assert_eq!(memory.used(), baseline);
    for (logical, physical) in [
        (0, 0),
        (22, 1),
        (23, 2),
        (27, 6),
        (28, 7),
        (30, 9),
        (32, 11),
        (42, 14),
        (50, 20),
        (60, 21),
    ] {
        let mut raw = Vec::new();
        null_literal(&mut raw, logical, physical);
        let mut reader = CatalogCursor::new(raw.as_slice(), 0, raw.len() as u64).unwrap();
        assert_eq!(
            reader.literal(&memory, (logical, physical)).unwrap(),
            NativeDefaultFacts::Null
        );
        assert_eq!(reader.at, raw.len() as u64);
    }
    let mut wrong = Vec::new();
    null_literal(&mut wrong, 50, 20);
    let mut reader = CatalogCursor::new(wrong.as_slice(), 0, wrong.len() as u64).unwrap();
    assert!(reader.literal(&memory, (23, 2)).is_err());
}
#[test]
fn dc_native_catalog_rejects_nonbuiltin_type_duplicate_table_and_bad_suffix() {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let catalog = catalog_fixture();
    let bytes = wrap_catalog(&catalog, &[]);
    let mut name = None;
    trace_native_catalog43(bytes.as_slice(), &memory, &mut |event| {
        if let NativeCatalogEvent::Table {
            id: 1, name: span, ..
        } = event
        {
            name = Some(span)
        }
        Ok(())
    })
    .unwrap();
    let name = name.unwrap();
    let id_offset = name.end as usize;
    let mut duplicate = bytes.clone();
    duplicate[id_offset..id_offset + 8].copy_from_slice(&0u64.to_le_bytes());
    assert!(trace_native_catalog43(duplicate.as_slice(), &memory, &mut |_| Ok(())).is_err());
    let json_at = bytes.windows(4).position(|v| v == b"JSON").unwrap();
    let mut custom = bytes.clone();
    custom[json_at..json_at + 4].copy_from_slice(b"JUNK");
    assert!(trace_native_catalog43(custom.as_slice(), &memory, &mut |_| Ok(())).is_err());
    let mut suffix = bytes.clone();
    let end = PAGE_BYTES as usize + catalog.len();
    suffix[end - 8..end].copy_from_slice(&1u64.to_le_bytes());
    assert!(trace_native_catalog43(suffix.as_slice(), &memory, &mut |_| Ok(())).is_err());
}

fn catalog_with_index(entry_name: &str, index_name: &str) -> Vec<u8> {
    let mut catalog = catalog_fixture();
    // The fixture ends with six empty sets, starting with the index set.
    let set = catalog.len() - 6 * 16;
    let mut index = Vec::new();
    put64(&mut index, 1);
    put64(&mut index, 1);
    index.push(42);
    put_text(&mut index, entry_name);
    put64(&mut index, 0);
    index.push(0);
    put_text(&mut index, "HASH");
    put64(&mut index, 12);
    put_text(&mut index, index_name);
    put64(&mut index, 1);
    put32(&mut index, 0);
    put64(&mut index, 0);
    drop(catalog.splice(set..set + 16, index));
    catalog
}

#[test]
fn dc_native_catalog_index_binds_table_property_and_names() {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let catalog = catalog_with_index("12_pk_Table12_id", "pk_Table12_id");
    let bytes = wrap_catalog(&catalog, &[]);
    let mut indexes = 0;
    let facts = trace_native_catalog43(bytes.as_slice(), &memory, &mut |event| {
        if let NativeCatalogEvent::Index {
            entry,
            table,
            property,
            name,
            kind,
        } = event
        {
            assert_eq!((entry, table, property), (0, 12, 0));
            assert_eq!(
                &bytes[name.start as usize..name.end as usize],
                b"pk_Table12_id"
            );
            assert_eq!(&bytes[kind.start as usize..kind.end as usize], b"HASH");
            indexes += 1;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(indexes, 1);
    assert_eq!(facts.indexes, 1);

    for (entry, name, tag) in [
        ("12_pk_Table12_id", "pk_Table21_id", 84),
        ("21_pk_Table12_id", "pk_Table12_id", 85),
    ] {
        let bytes = wrap_catalog(&catalog_with_index(entry, name), &[]);
        assert!(matches!(
            trace_native_catalog43(bytes.as_slice(), &memory, &mut |event| {
                assert!(!matches!(event, NativeCatalogEvent::Index { .. }));
                Ok(())
            }),
            Err(NativeUnknown::UnsupportedField { tag: failure, .. }) if failure == tag
        ));
    }
}

fn metadata_descriptor(bytes: &mut Vec<u8>, values: u64, tag: u8) {
    put32(bytes, u32::MAX);
    put32(bytes, 0);
    put64(bytes, values);
    bytes.extend([0; 32]);
    bytes.push(tag);
}
fn primitive_chunk(bytes: &mut Vec<u8>, logical: u8, physical: u8, values: u64) {
    bytes.extend([logical, physical, 0]);
    metadata_descriptor(bytes, values, 3);
    bytes.extend([1, 0]);
}
#[test]
fn dc_native_metadata_empty_dictionary_and_implicit_visible_version_tail() {
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let mut metadata = Vec::new();
    put64(&mut metadata, 112);
    for table in 0..112 {
        put64(&mut metadata, table);
        put64(&mut metadata, if table == 0 { 1 } else { 0 });
        if table == 0 {
            put64(&mut metadata, 0);
            metadata.extend([1, 0, 1]);
            put64(&mut metadata, 1);
            metadata.push(1);
            put64(&mut metadata, 1);
            metadata.extend([50, 20, 0]);
            metadata_descriptor(&mut metadata, 4097, 0);
            metadata.extend([1, 1]);
            metadata_descriptor(&mut metadata, 4097, 3);
            primitive_chunk(&mut metadata, 28, 7, 4097);
            primitive_chunk(&mut metadata, 27, 6, 1);
            primitive_chunk(&mut metadata, 30, 9, 0);
            put64(&mut metadata, 0);
            metadata.push(1);
            put64(&mut metadata, 1);
            metadata.extend([1, 2, 1]);
            put64(&mut metadata, 1);
        }
        put64(&mut metadata, if table == 0 { 4097 } else { 0 });
        put64(&mut metadata, 1);
        metadata.push(0);
        put64(&mut metadata, 0);
    }
    let bytes = wrap_catalog(&catalog_fixture(), &metadata);
    let mut group_rows = 0;
    let facts = trace_native_metadata43(bytes.as_slice(), &memory, &mut |event| {
        if let NativeMetadataEvent::Group { rows, .. } = event {
            group_rows += rows;
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(facts.tables, 112);
    assert_eq!(group_rows, 4097);
    assert_eq!(facts.chunks, 1);
    let truncated = &bytes[..bytes.len() - PAGE_BYTES as usize];
    assert!(trace_native_metadata43(truncated, &memory, &mut |_| Ok(())).is_err());
}
#[test]
#[ignore = "requires separately generated synthetic public-producer fixture directory"]
fn dc_native_actual_producer187_catalog_metadata_checkpoint() {
    use std::collections::BTreeMap;
    use {
        crate::storage::maintenance::inspection::validation::BorrowedFileSource,
        crate::storage::maintenance::inspection::validation::ByteSource,
    };
    let root = std::path::PathBuf::from(
        std::env::var_os("DC_S3_NATIVE_FIXTURES")
            .expect("set explicit synthetic fixture directory"),
    );
    let oracle: serde_json::Value =
        serde_json::from_slice(&std::fs::read(root.join("oracle-results.json")).unwrap()).unwrap();
    for case in oracle["cases"].as_array().unwrap() {
        let name = case["fixture"].as_str().unwrap();
        assert!(name.starts_with("synthetic_native_"));
        let (mut file, memory) = oracle_input(&root, name);
        let source = BorrowedFileSource::new(&mut file, &memory).unwrap();
        let mut tables = BTreeMap::new();
        let table_name = |span: crate::storage::maintenance::inspection::validation::Span| {
            let mut bytes = vec![0; (span.end - span.start) as usize];
            let mut at = 0;
            while at < bytes.len() {
                let n = source
                    .read_at(span.start + at as u64, &mut bytes[at..])
                    .unwrap();
                assert!(n > 0);
                at += n;
            }
            String::from_utf8(bytes).unwrap()
        };
        let catalog = trace_native_catalog43(&source, &memory, &mut |event| {
            if let NativeCatalogEvent::Table { id, name, node } = event {
                tables.insert(id, (table_name(name), node));
            }
            Ok(())
        })
        .unwrap();
        let mut expected = BTreeMap::new();
        for row in case["native_oracles"].as_array().unwrap().last().unwrap()["rows"]
            .as_array()
            .unwrap()
        {
            let id = row[0]
                .as_str()
                .unwrap()
                .strip_prefix("UInt64(")
                .unwrap()
                .strip_suffix(')')
                .unwrap()
                .parse::<u64>()
                .unwrap();
            let native_name = row[1]
                .as_str()
                .unwrap()
                .strip_prefix("String(")
                .unwrap()
                .strip_suffix(')')
                .unwrap();
            let name = serde_json::from_str::<String>(native_name).unwrap();
            expected.insert(id, (name, row[2].as_str().unwrap() == "String(\"NODE\")"));
        }
        assert_eq!(tables, expected);
        assert_eq!(catalog.tables, 112);
        assert_eq!(catalog.indexes, 20);
        let mut rows = 0;
        let metadata = trace_native_metadata43(&source, &memory, &mut |event| {
            if let NativeMetadataEvent::Group { rows: n, .. } = event {
                rows += n;
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(metadata.tables, 62);
        assert_eq!(metadata.indexes, 20);
        let response: serde_json::Value =
            serde_json::from_slice(&std::fs::read(root.join(name).join("response.json")).unwrap())
                .unwrap();
        assert_eq!(
            rows,
            response["node_rows"].as_u64().unwrap() + response["edge_rows"].as_u64().unwrap()
        );
    }
}

pub(super) fn oracle_input(root: &std::path::Path, name: &str) -> (std::fs::File, CleanupMemory) {
    let path = root
        .join(name)
        .join(".codebaseGraph")
        .join(format!("{name}_graph.ldb"));
    let file = std::fs::File::open(path).unwrap();
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    (file, memory)
}
