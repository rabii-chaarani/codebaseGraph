use super::*;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn partition_ids_preserve_sha1_padding_boundaries() {
    for (length, expected) in [
        (0, "da39a3ee5e6b4b0d3255"),
        (55, "c1c8bbdc22796e28c0e1"),
        (56, "c2db330f6083854c99d4"),
        (63, "03f09f5b158a7a8cdad9"),
        (64, "0098ba824b5c16427bd7"),
        (65, "11655326c708d70319be"),
        (128, "ad5b3fdbcb526778c283"),
    ] {
        assert_eq!(partition_id(&"a".repeat(length)), expected);
    }
}

#[test]
fn stable_hashes_match_reference_values() {
    assert_eq!(sha1_prefix_hex(b"abc"), "a9993e364706816aba3e");
    assert_eq!(partition_id("src/lib.rs"), "b24749917179fb5e3e61");
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}

#[test]
fn sha256_file_streams_file_content() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("codebase_graph_hash_{nanos}.txt"));
    fs::write(&path, b"abc").unwrap();
    assert_eq!(search_checksum(&path).unwrap(), sha256_hex(b"abc"));

    let digest = sha256_file(&path).unwrap();
    fs::remove_file(&path).unwrap();

    assert_eq!(
        digest,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
}
