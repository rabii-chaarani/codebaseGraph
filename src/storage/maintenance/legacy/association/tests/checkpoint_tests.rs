use super::*;
#[test]
fn dc_legacy_fixed_certificate_rejects_reserved_and_torn_frames() {
    let root = std::env::temp_dir().join(format!(
        "legacy-codec-{}",
        crate::storage::layout::generation::managed_generation_id()
    ));
    std::fs::create_dir(&root).unwrap();
    let path = root.join("payload");
    std::fs::write(&path, b"\"key\"").unwrap();
    let stamp =
        FixedFileStamp::capture(&File::open(&path).unwrap(), FixedControlKind::File).unwrap();
    let fields = [Span { start: 0, end: 5 }; 5];
    let facts = [
        LegacyProjectedFact {
            domain: 1,
            ordinal: 0,
            fields,
        },
        LegacyProjectedFact {
            domain: 2,
            ordinal: 1,
            fields,
        },
        LegacyProjectedFact {
            domain: 3,
            ordinal: 2,
            fields,
        },
        LegacyProjectedFact {
            domain: 4,
            ordinal: 3,
            fields,
        },
        LegacyProjectedFact {
            domain: 4,
            ordinal: 4,
            fields,
        },
    ];
    let certificate = LegacyCacheCertificate {
        logical_len: None,
        key: [1; 32],
        stamp,
        digest: [2; 32],
        facts,
        rows: 5,
        loader_usable: true,
    };
    let mut bytes = [0; LEGACY_CERTIFICATE_BYTES];
    certificate.encode(&mut bytes);
    assert!(LegacyCacheCertificate::decode(&bytes).is_ok());
    for cut in 0..bytes.len() {
        let mut torn = bytes;
        torn[cut..].fill(0);
        if torn != bytes {
            assert!(LegacyCacheCertificate::decode(&torn).is_err(), "cut {cut}")
        }
    }
    let mut reserved = bytes;
    reserved[700] = 1;
    checksum(&mut reserved);
    assert!(LegacyCacheCertificate::decode(&reserved).is_err());
    let mut domain = bytes;
    put_u64(&mut domain[160..], 9);
    checksum(&mut domain);
    assert!(LegacyCacheCertificate::decode(&domain).is_err());
    std::fs::remove_dir_all(root).unwrap();
}
#[test]
fn dc_legacy_streaming_native_schema_matches_current_assets() {
    let value: serde_json::Value =
        serde_json::from_str(include_str!("../../../../../../assets/graph_schema.json")).unwrap();
    let mut nodes = std::collections::BTreeSet::new();
    for node in value["node_types"].as_array().unwrap() {
        nodes.insert(node["name"].as_str().unwrap());
    }
    for relation in value["relation_types"].as_array().unwrap() {
        for field in ["source_types", "target_types"] {
            for n in relation[field].as_array().unwrap() {
                nodes.insert(n.as_str().unwrap());
            }
        }
    }
    assert_eq!(nodes.into_iter().collect::<Vec<_>>(), TABLE_NAMES[..37]);
    assert_eq!(ENDPOINTS.len(), 396);
}

#[test]
fn compressed_certificate_has_an_independent_checked_logical_length() {
    let root = crate::test_paths::unique_temp_dir("v3-certificate");
    std::fs::create_dir_all(&root).unwrap();
    let file = File::create(root.join("physical")).unwrap();
    file.set_len(40).unwrap();
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    let facts = [1, 2, 3, 4, 4].map(|domain| LegacyProjectedFact {
        domain,
        ordinal: 0,
        fields: [Span { start: 1, end: 100 }; 5],
    });
    let certificate = LegacyCacheCertificate {
        logical_len: Some(100),
        stamp,
        rows: 5,
        key: [1; 32],
        digest: [2; 32],
        facts,
        loader_usable: true,
    };
    let mut bytes = [0; LEGACY_CERTIFICATE_BYTES];
    certificate.encode(&mut bytes);
    assert_eq!(&bytes[..8], b"CGLGCF02");
    let restored = LegacyCacheCertificate::decode(&bytes).unwrap();
    assert_eq!(restored.logical_len, Some(100));
    assert_eq!(restored.stamp.len(), 40);
    for len in [0, 99, u64::MAX] {
        let mut bad = bytes;
        put_u64(&mut bad[648..], len);
        checksum(&mut bad);
        assert!(LegacyCacheCertificate::decode(&bad).is_err());
    }
    bytes[..8].copy_from_slice(b"CGLGCF01");
    checksum(&mut bytes);
    assert!(LegacyCacheCertificate::decode(&bytes).is_err());
    drop(file);
    std::fs::remove_dir_all(root).unwrap();
}
