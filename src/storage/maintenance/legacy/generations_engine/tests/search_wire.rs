use super::*;
use crate::storage::locks::FixedControlKind;

use crate::storage::layout::generation::managed_generation_id;
use std::fs;

#[test]
fn legacy_search_fixed_rows_check_frequencies_and_reserved_bytes() {
    let mut posting = [0; 12];
    posting[8..].copy_from_slice(&1u32.to_le_bytes());
    assert!(recognizes(8, b"CBGPS001", &posting));
    posting[8] = 0;
    assert!(!recognizes(8, b"CBGPS001", &posting));
    assert!(!recognizes(8, b"CBGPS001", &posting[..11]));

    let mut length = [0; 12];
    length[8] = 1;
    assert!(recognizes(9, b"CBGDL001", &length));
    length[9] = 1;
    assert!(
        !recognizes(9, b"CBGDL001", &length),
        "reserved length-row bytes must remain zero"
    );
}

#[test]
fn legacy_search_variable_rows_check_lexicon_order_and_document_layer() {
    assert!(recognizes(7, b"CBGLX001", &lexicon(b"alpha", b"beta", 20)));
    assert!(!recognizes(7, b"CBGLX001", &lexicon(b"beta", b"alpha", 20)));
    assert!(!recognizes(7, b"CBGLX001", &lexicon(b"alpha", b"beta", 21)));

    let semantic = br#"{"id":"node","node_type":"Fn","index_order":7,"layer":"semantic"}"#;
    let unknown = br#"{"id":"node","node_type":"Fn","index_order":7,"layer":"unknown"}"#;
    assert!(recognizes(10, b"CBGDC001", &framed(semantic)));
    assert!(!recognizes(10, b"CBGDC001", &framed(unknown)));
}

#[test]
fn legacy_search_offsets_start_at_the_header_and_increase() {
    let offsets = |first: u64, next: u64| [first.to_le_bytes(), next.to_le_bytes()].concat();
    assert!(recognizes(11, b"CBGDO001", &offsets(8, 80)));
    assert!(!recognizes(11, b"CBGDO001", &offsets(9, 80)));
    assert!(!recognizes(11, b"CBGDO001", &offsets(8, 8)));
}

fn recognizes(index: u16, magic: &[u8; 8], payload: &[u8]) -> bool {
    let mut wire = magic.to_vec();
    wire.extend_from_slice(payload);
    let fixture = SearchFixture::new();
    let path = fixture.0.join("search.bin");
    fs::write(&path, wire).unwrap();
    let mut file = File::open(path).unwrap();
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).unwrap();
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    recognize_search(index, &mut file, stamp, &memory).is_ok()
}

fn lexicon(first: &[u8], second: &[u8], offset: u64) -> Vec<u8> {
    let mut bytes = Vec::new();
    for (text, offset) in [(first, 8), (second, offset)] {
        bytes.extend(framed(text));
        bytes.extend_from_slice(&offset.to_le_bytes());
        bytes.extend_from_slice(&1u32.to_le_bytes());
    }
    bytes
}

fn framed(payload: &[u8]) -> Vec<u8> {
    let mut record = (payload.len() as u32).to_le_bytes().to_vec();
    record.extend_from_slice(payload);
    record
}

struct SearchFixture(PathBuf);

impl SearchFixture {
    fn new() -> Self {
        let path =
            std::env::temp_dir().join(format!("legacy-search-wire-{}", managed_generation_id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for SearchFixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
