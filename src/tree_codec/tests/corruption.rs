use super::*;
use std::io::Read;

#[test]
fn rejects_over_window_match_with_valid_tree_and_fresh_receipt() {
    let long = "a".repeat(159);
    let mut source = format!("fn f0() {{ let {long}x = 0; }}\n");
    for i in 1..22 {
        source.push_str(&format!("fn f{i}() {{ let x{i} = {i}; }}\n"));
    }
    source.push_str(&format!("fn f22() {{ let {long}y = 22; }}\n"));
    let p = profile("rust");
    let codec = TreeCodec::new(&p, [0x95; 32]).unwrap();
    let source_hash = Sha256::digest(&source).into();

    // One 2,508-byte valid tree payload. Its final match resolves to offset
    // 2,096; changing only the frame window descriptor makes that illegal.
    let over_window =
        include_bytes!("../../../vendor/zstd-native-0.1.2/src/fixtures/valid_tree_over_window.zst");
    let mut allowed = over_window.to_vec();
    allowed[5] = 16; // The original 4 KiB window.
    assert!(codec
        .decode(&allowed, source_hash, Sha256::digest(&allowed).into())
        .is_ok());
    assert!(codec
        .decode(over_window, source_hash, Sha256::digest(over_window).into(),)
        .is_err());
}

#[test]
fn rejects_match_beyond_announced_window_in_slice_and_stream() {
    // The three-block frame advertises 1024 bytes but its final sequence
    // matches 900 bytes at offset 1500. The control uses offset 1024.
    let over_window =
        include_bytes!("../../../vendor/zstd-native-0.1.2/src/fixtures/over_window.zst");
    let at_window = include_bytes!("../../../vendor/zstd-native-0.1.2/src/fixtures/at_window.zst");
    let mut raw = vec![0; 2400];
    assert_eq!(
        crate::zstd_native::decompress_to_slice(at_window, &mut raw).unwrap(),
        1924
    );
    raw.truncate(1924);
    let mut bad_raw = vec![0; 2400];
    assert!(crate::zstd_native::decompress_to_slice(over_window, &mut bad_raw).is_err());

    let mut stream = Vec::new();
    crate::zstd_native::Decoder::new(at_window.as_slice())
        .read_to_end(&mut stream)
        .unwrap();
    assert_eq!(stream, raw);
    stream.clear();
    assert!(crate::zstd_native::Decoder::new(over_window.as_slice())
        .read_to_end(&mut stream)
        .is_err());
}
#[test]
fn rejects_wrong_receipt_key_and_grammar() {
    let p = profile("rust");
    let codec = TreeCodec::new(&p, [0; 32]).unwrap();
    let frame = codec.build("").unwrap();
    let source = Sha256::digest("").into();
    assert!(codec.decode(&frame.bytes, source, [1; 32]).is_err());
    assert!(codec.decode(&frame.bytes, [1; 32], frame.checksum).is_err());
    let other = TreeCodec::new(&p, [1; 32]).unwrap();
    assert!(other.decode(&frame.bytes, source, frame.checksum).is_err());
}

fn rejected(bytes: &[u8]) {
    let p = profile("rust");
    let codec = TreeCodec::new(&p, [0; 32]).unwrap();
    assert!(codec
        .decode(
            bytes,
            Sha256::digest("").into(),
            Sha256::digest(bytes).into()
        )
        .is_err());
}
#[test]
fn rejects_malformed_frames_even_with_fresh_receipts() {
    let p = profile("rust");
    let mut bytes = TreeCodec::new(&p, [0; 32])
        .unwrap()
        .build("")
        .unwrap()
        .bytes;
    for i in 0..bytes.len() {
        rejected(&bytes[..i]);
    }
    rejected(&bytes.repeat(2));
    bytes.push(0);
    rejected(&bytes);
    bytes.pop();
    *bytes.last_mut().unwrap() ^= 1;
    rejected(&bytes);
}

fn corrupt_raw(raw: &[u8]) {
    rejected(&crate::tree_codec::frame::compress(raw).unwrap());
}

#[test]
fn rejects_malformed_records_inside_valid_frames() {
    let p = profile("rust");
    let frame = TreeCodec::new(&p, [0; 32]).unwrap().build("").unwrap();
    let raw = crate::zstd_native::decompress(&frame.bytes).unwrap();
    // Empty Rust tree. The dictionary count follows magic and the 32-byte key.
    let offset = 37;
    assert_eq!(
        raw[offset..offset + 13],
        [1, 0, 1, 1, 0, 0, 1, 0, 0, 0, 0, 1, 11]
    );
    for (at, value) in [
        (0, 0),
        (4, 2),
        (37, 2),
        (39, 0),
        (40, 0),
        (41, 1),
        (42, 1),
        (43, 2),
        (44, 1),
        (45, 1),
        (46, 1),
        (47, 8),
        (48, 2),
        (50, 255),
    ] {
        let mut bad = raw.clone();
        bad[at] = value;
        corrupt_raw(&bad);
    }
    for end in 0..raw.len() {
        corrupt_raw(&raw[..end]);
    }
    corrupt_raw(&[&raw[..], &[0]].concat());
    for bytes in [
        &[128, 0][..],
        &[255, 255, 255, 255, 16],
        &[255, 255, 255, 255, 15],
    ] {
        corrupt_raw(&[&raw[..offset], bytes, &raw[offset + 1..]].concat());
    }
}

#[test]
fn rejects_excessive_expansion_before_allocating() {
    use crate::tree_codec::budget::Budget;
    let mut budget = Budget::new();
    assert!(budget.reserve::<usize>(usize::MAX).is_err());
    budget.charge::<u8>((256 << 20) - 4).unwrap();
    assert_eq!(budget.preview("test").unwrap(), "test");
    assert!(budget.preview("test").is_err());
    // Standard frame magic, checksummed, four-byte size, last empty block.
    let mut bytes = vec![40, 181, 47, 253, 0x84, 0];
    bytes.extend_from_slice(&((128u32 << 20) + 1).to_le_bytes());
    bytes.extend_from_slice(&[1, 0, 0, 153, 233, 216, 81]);
    rejected(&bytes);
    bytes[5] = 0x60;
    bytes[6..10].copy_from_slice(&1u32.to_le_bytes());
    rejected(&bytes);
}

fn reject_tree(change: impl FnOnce(&mut crate::api::NamedTree)) {
    reject_changed_tree("fn f() { let x = 1 }", change);
}

fn reject_changed_tree(source: &str, change: impl FnOnce(&mut crate::api::NamedTree)) {
    use crate::tree_codec::{encode, frame};
    let p = profile("rust");
    let codec = TreeCodec::new(&p, [0; 32]).unwrap();
    let digest = Sha256::digest(source).into();
    let mut tree = parse_named_tree(source, &p).unwrap();
    change(&mut tree);
    let raw = encode::payload(source, &tree, codec.key(digest)).unwrap();
    let bytes = frame::compress(&raw).unwrap();
    assert!(codec
        .decode(&bytes, digest, Sha256::digest(&bytes).into())
        .is_err());
}

#[test]
fn rejects_inconsistent_ancestry_and_ranges() {
    reject_tree(|t| t.nodes[2].parent = Some(0));
    reject_tree(|t| t.nodes[1].subtree_end = 2);
    reject_tree(|t| t.nodes[1].bytes = 1..2);
    reject_tree(|t| t.nodes[1].preview = Some("fn f() { let x = 1 }".into()));
    reject_tree(|t| t.nodes[0].has_error = false);
    reject_tree(|t| t.missing_tokens[0].byte = 200);
    reject_tree(|t| t.missing_tokens[0].parent = t.nodes.len());
}
#[test]
fn rejects_anonymous_kind_as_named_child() {
    reject_tree(|t| t.nodes[2].kind = ";");
}
#[test]
fn rejects_named_kind_as_anonymous_diagnostic() {
    reject_tree(|t| t.missing_tokens[0].kind = "identifier");
}

#[test]
fn rejects_raw_block_larger_than_frame_window() {
    let p = profile("rust");
    let codec = TreeCodec::new(&p, [0; 32]).unwrap();
    let source = "fn f() {}\n".repeat(40);
    let built = codec.build(&source).unwrap();
    let raw = crate::zstd_native::decompress(&built.bytes).unwrap();
    assert!((1025..=131072).contains(&raw.len()));
    // A raw final block and the original content checksum. The frame
    // window descriptor declares only 1024 bytes.
    let mut bytes = vec![40, 181, 47, 253, 0x84, 0];
    let size = raw.len() as u32;
    bytes.extend_from_slice(&size.to_le_bytes());
    bytes.extend_from_slice(&((size << 3) | 1).to_le_bytes()[..3]);
    bytes.extend_from_slice(&raw);
    bytes.extend_from_slice(&built.bytes[built.bytes.len() - 4..]);
    let digest = Sha256::digest(&source).into();
    assert!(codec
        .decode(&bytes, digest, Sha256::digest(&bytes).into())
        .is_err());
}

#[test]
fn rejects_missing_nodes_with_children() {
    reject_tree(|t| {
        for node in &mut t.nodes {
            node.bytes = 0..0;
            node.preview = None;
        }
        t.nodes[1].missing = true;
        t.missing_tokens.clear();
    });
}

#[test]
fn rejects_anonymous_insertion_owned_by_a_missing_leaf() {
    reject_tree(|t| {
        let i = t.nodes.len() - 1;
        let leaf = &mut t.nodes[i];
        leaf.missing = true;
        leaf.has_error = true;
        leaf.bytes = leaf.bytes.end..leaf.bytes.end;
        leaf.preview = None;
        t.missing_tokens[0].parent = i;
        t.missing_tokens[0].byte = leaf.bytes.end;
        let mut next = leaf.parent;
        while let Some(parent) = next {
            t.nodes[parent].has_error = true;
            next = t.nodes[parent].parent;
        }
    });
}

#[test]
fn rejects_insertions_inside_another_child() {
    reject_tree(|tree| {
        tree.missing_tokens[0].parent = 0;
        tree.missing_tokens[0].byte = 1;
    });
}

#[test]
fn rejects_impossible_native_node_index() {
    reject_tree(|t| t.nodes[2].child_index = u32::MAX as usize);
}

#[test]
fn rejects_impossible_native_token_index() {
    reject_tree(|t| t.missing_tokens[0].child_index = u32::MAX as usize);
}

#[test]
fn rejects_internal_error_without_recovery_cost() {
    reject_changed_tree("x", |t| {
        let node = &mut t.nodes[1];
        assert!(node.error && node.has_error && node.subtree_end > 2);
        node.has_error = false;
    });
}
