use super::*;
use crate::artifact_store::ArtifactExpectations;
use std::fs;

#[test]
fn v3_independent_frame_roundtrip_and_strict_boundary() {
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();
    let root = unique_temp_dir("strict-cache-frame");
    let store = ArtifactStore::new(&root);
    let partition = sample_partition_for_key(&key);
    let expected = ArtifactExpectations {
        path: &snapshot.path,
        content_hash: &snapshot.content_hash,
        language: "rust",
    };
    store.store_partition(&key, &partition).unwrap();
    let file = root.join(&key[..2]).join(&key).join("partition.json");
    let bytes = fs::read(&file).unwrap();
    assert_eq!(&bytes[..4], b"\x28\xb5\x2f\xfd");
    assert!(store.load_partition(&key, &expected).unwrap().is_some());
    for invalid in [
        bytes[..bytes.len() - 1].to_vec(),
        [bytes.as_slice(), b" "].concat(),
        bytes.repeat(2),
        [bytes.as_slice(), pack(b"").as_slice()].concat(),
        [bytes.as_slice(), b"\x50\x2a\x4d\x18\0\0\0\0"].concat(),
    ] {
        fs::write(&file, invalid).unwrap();
        assert!(store.load_partition(&key, &expected).unwrap().is_none());
    }
    fs::remove_dir_all(root).unwrap();
}

pub(crate) fn unpack(bytes: &[u8]) -> Vec<u8> {
    zstd_native::decompress(bytes).unwrap()
}

pub(crate) fn pack(bytes: &[u8]) -> Vec<u8> {
    use std::io::Write;
    let mut encoder = zstd_native::Encoder::new(Vec::new(), 3);
    encoder.set_checksum(true).unwrap();
    encoder
        .set_pledged_src_size(Some(bytes.len() as u64))
        .unwrap();
    encoder.write_all(bytes).unwrap();
    encoder.finish().unwrap()
}

#[test]
fn compatible_v2_keys_and_payloads_are_preserved() {
    let request = sample_request();
    let snapshot = sample_snapshot();
    let profile = request.profiles.first();
    let old = ArtifactStore::versioned_key(&request, &snapshot, profile, 2).unwrap();
    let key = ArtifactStore::key_for_request(&request, &snapshot, profile).unwrap();
    assert_ne!(old, key);
    let partition = sample_partition_for_key(&old);
    let envelope = serde_json::json!({
        "format_version": 2, "artifact_key": old,
        "partition_payload_sha256": partition_payload_sha256(&partition).unwrap(),
        "partition": partition
    });
    let root = unique_temp_dir("legacy-raw-partition");
    let dir = root.join(&old[..2]).join(&old);
    fs::create_dir_all(&dir).unwrap();
    fs::File::create(root.join(".use.lock")).unwrap();
    let payload = dir.join("partition.json");
    let bytes = serde_json::to_vec_pretty(&envelope).unwrap();
    fs::write(&payload, &bytes).unwrap();
    let expected = ArtifactExpectations {
        path: &snapshot.path,
        content_hash: &snapshot.content_hash,
        language: "rust",
    };
    let store = ArtifactStore::new(&root);
    assert!(store
        .load_version(&old, &expected, super::super::Format::Legacy)
        .unwrap()
        .is_some());
    assert_eq!(fs::read(payload).unwrap(), bytes);
    assert!(!root.join(&key[..2]).join(&key).exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn writer_frames_have_bounded_windows_and_reject_forged_sizes() {
    use super::super::codec::Frame;
    use std::io::Read;
    let large = "東京".repeat(500_000);
    let bytes = pack(large.as_bytes());
    let mut frame = Frame::open(bytes.as_slice()).unwrap();
    let mut result = Vec::new();
    frame.read_to_end(&mut result).unwrap();
    assert_eq!(result, large.as_bytes());

    let mut oversized = bytes.clone();
    assert_eq!(oversized[4] & 32, 0);
    oversized[5] = 0x70;
    assert!(Frame::open(oversized.as_slice()).is_err());
    let mut unbounded = bytes;
    unbounded[4] &= 0x3f;
    assert!(Frame::open(unbounded.as_slice()).is_err());
}

#[test]
fn identical_non_ascii_partitions_write_identical_bytes_across_threads() {
    let key = "b".repeat(64);
    let mut partition = sample_partition_for_key(&key);
    partition.nodes[0].metadata = serde_json::json!({"name":"東京"});
    let digest = partition_payload_sha256(&partition).unwrap();
    let encode = || {
        let mut wire = Vec::new();
        super::super::envelope::write_envelope(&mut wire, &key, &digest, &partition).unwrap();
        wire
    };
    let reference = encode();
    std::thread::scope(|scope| {
        let a = scope.spawn(encode);
        let b = scope.spawn(encode);
        assert_eq!(reference, a.join().unwrap());
        assert_eq!(reference, b.join().unwrap());
    });
    let object: serde_json::Value = serde_json::from_slice(&unpack(&reference)).unwrap();
    assert_eq!(object["format_version"], 3);
    assert_eq!(
        object["partition"],
        serde_json::to_value(&partition).unwrap()
    );
}

#[test]
fn raw_json_must_not_be_reused_under_a_current_key() {
    let request = sample_request();
    let snapshot = sample_snapshot();
    let key =
        ArtifactStore::key_for_request(&request, &snapshot, request.profiles.first()).unwrap();
    let root = unique_temp_dir("wrong-wire");
    let store = ArtifactStore::new(&root);
    let partition = sample_partition_for_key(&key);
    store.store_partition(&key, &partition).unwrap();
    let file = root.join(&key[..2]).join(&key).join("partition.json");
    let mut object: serde_json::Value =
        serde_json::from_slice(&unpack(&fs::read(&file).unwrap())).unwrap();
    object["format_version"] = 2.into();
    fs::write(&file, serde_json::to_vec(&object).unwrap()).unwrap();
    let expected = ArtifactExpectations {
        path: &snapshot.path,
        content_hash: &snapshot.content_hash,
        language: "rust",
    };
    assert!(store.load_partition(&key, &expected).unwrap().is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fragmented_header_still_decodes_one_frame() {
    use std::io::{BufReader, Read};
    let input = pack(b"complete");
    let reader = BufReader::with_capacity(2, input.as_slice());
    let mut output = Vec::new();
    super::super::codec::Frame::open(reader)
        .unwrap()
        .read_to_end(&mut output)
        .unwrap();
    assert_eq!(output, b"complete");
}
