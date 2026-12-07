use super::*;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use sha2::Digest;
fn scan(bytes: &[u8]) -> Result<([u8; 32], [u8; 32]), JsonFailure> {
    let memory = CleanupMemory::new(16384).unwrap();
    MaintenanceJsonReader::new(bytes, &memory)?.finish()
}
#[test]
fn dc_json_differential_producer_whitespace_hash() {
    let values = [
        serde_json::json!({"x": [null, true, -1, 0.5, "é\n\\\""], "metadata": {"z": 1, "a": 2}}),
        serde_json::json!([]),
    ];
    for value in values {
        let pretty = serde_json::to_vec_pretty(&value).unwrap();
        let compact = serde_json::to_vec(&value).unwrap();
        let (raw, stripped) = scan(&pretty).unwrap();
        assert_eq!(raw, <[u8; 32]>::from(Sha256::digest(&pretty)));
        assert_eq!(stripped, <[u8; 32]>::from(Sha256::digest(&compact)));
    }
}
#[test]
fn dc_json_producer_defaults_and_nonfinite_are_only_facts() {
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Typed {
        confidence: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        optional: Option<String>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        rows: Vec<String>,
    }
    for confidence in [0.5, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let value = Typed {
            confidence,
            optional: None,
            rows: Vec::new(),
        };
        let pretty = serde_json::to_vec_pretty(&value).unwrap();
        let compact = serde_json::to_vec(&value).unwrap();
        assert_eq!(
            scan(&pretty).unwrap().1,
            <[u8; 32]>::from(Sha256::digest(&compact))
        );
        assert_eq!(
            serde_json::from_slice::<Typed>(&pretty).is_ok(),
            confidence.is_finite()
        );
        // Token acceptance and a matching compact hash do NOT certify that
        // typed deserialization (including GraphEdgeRow) can read it.
    }
}
#[test]
fn dc_json_long_string_dense_values_fixed_account() {
    let input = format!("[\"{}\",{}0]", "é".repeat(100_000), "0,".repeat(100_000));
    let memory = CleanupMemory::new(16384).unwrap();
    let floor = memory.used();
    MaintenanceJsonReader::new(input.as_bytes(), &memory)
        .unwrap()
        .finish()
        .unwrap();
    assert_eq!(memory.used(), floor);
    assert!(memory.peak() < 16384);
}
#[test]
fn dc_json_unicode_duplicate_keys_and_lexical_facts() {
    let input = r#"{"x":"\uD83D\uDE00","x":"😀"}"#.as_bytes();
    let memory = CleanupMemory::new(16384).unwrap();
    let mut reader = MaintenanceJsonReader::new(input, &memory).unwrap();
    let mut strings = Vec::new();
    while let Some(token) = reader.next_token().unwrap() {
        if let TokenKind::String {
            key: false,
            decoded_len,
            decoded_sha256,
            producer_escapes,
        } = token.kind
        {
            strings.push((decoded_len, decoded_sha256, producer_escapes));
        }
    }
    assert_eq!(strings[0].0, 4);
    assert_eq!(strings[0].1, strings[1].1);
    assert!(!strings[0].2);
    assert!(strings[1].2);
}
#[test]
fn dc_json_rejects_malformed_trailing_utf8_and_matches_loader_depth() {
    for input in [
        b"".as_slice(),
        b"[1,]",
        b"{\"x\":1,}",
        b"01",
        b"1.",
        b"1e+",
        b"null true",
        br#""\uD800""#,
        b"\"\xff\"",
        b"[",
        b"{1:2}",
    ] {
        assert!(scan(input).is_err(), "{input:?}");
    }
    for depth in [126, 127, 128, 129] {
        let input = format!("{}0{}", "[".repeat(depth), "]".repeat(depth));
        assert_eq!(
            scan(input.as_bytes()).is_ok(),
            serde_json::from_str::<serde_json::Value>(&input).is_ok(),
            "depth={depth}"
        );
    }
    // Lexically valid JSON may exceed a loader's numeric range: facts only.
    assert!(scan(b"1e999999").is_ok());
    assert!(serde_json::from_slice::<serde_json::Value>(b"1e999999").is_err());
}
#[test]
fn dc_json_low_ceiling_releases_failed_construction() {
    let memory = CleanupMemory::new(4096).unwrap();
    let floor = memory.used();
    assert!(MaintenanceJsonReader::new(&b"null"[..], &memory).is_err());
    assert_eq!(memory.used(), floor);
}
