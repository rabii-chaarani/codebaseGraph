use super::{codec::BODY_BYTES, *};
use sha2::{Digest, Sha256};

fn address(number: u64) -> CursorAddress {
    let mut bytes = [0; ADDRESS_BYTES];
    bytes[..8].copy_from_slice(&number.to_be_bytes());
    CursorAddress(bytes)
}
#[test]
fn dc_cursor_restart_blocked_first_and_category_rotation() {
    let mut cursor = MaintenanceCursor::new([42; 32]);
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..510 {
        cursor = MaintenanceCursor::decode(&cursor.encode(), [42; 32]).unwrap();
        let mut selection = cursor.selection();
        // Reverse order falsifies dependence on directory enumeration order.
        for n in (0..250).rev() {
            selection.observe(WorkCategory::Canonical, address(n));
        }
        selection.observe(WorkCategory::Run, address(999));
        let (category, candidate) = selection.selected().unwrap();
        cursor.inspected(category, candidate); // candidate 0 remains blocked.
        if category == WorkCategory::Canonical {
            seen.insert(candidate);
        }
    }
    // Alternating categories prevents the large canonical namespace from
    // starving even one blocked run, while canonical resumes after blocked0.
    assert_eq!(seen.len(), 250);
    assert!(seen.contains(&address(249)));
}
#[test]
fn dc_cursor_wrap_and_all_categories() {
    let mut cursor = MaintenanceCursor::new([1; 32]);
    for _ in 0..2 {
        for expected in 0..CATEGORIES {
            let mut selection = cursor.selection();
            for index in (0..CATEGORIES).rev() {
                selection.observe(WorkCategory::from_index(index), address(1));
            }
            let (category, selected) = selection.selected().unwrap();
            assert_eq!(category as usize, expected);
            cursor.inspected(category, selected);
        }
    }
    assert!(MaintenanceCursor::new([1; 32])
        .selection()
        .selected()
        .is_none());
}
#[test]
fn dc_cursor_full_generation_address_and_short_adapter() {
    assert_eq!(CURSOR_BYTES, 1105);
    let short = [7; 64];
    assert_eq!(CursorAddress::from_short(short).as_short(), Some(short));
    let long = CursorAddress([b'g'; ADDRESS_BYTES]);
    assert_eq!(long.as_short(), None);
    let mut cursor = MaintenanceCursor::new([3; 32]);
    cursor.inspected(WorkCategory::Generation, long);
    let decoded = MaintenanceCursor::decode(&cursor.encode(), [3; 32]).unwrap();
    assert_eq!(decoded.after(WorkCategory::Generation), Some(long));
    let mut old_version = cursor.encode();
    old_version[..8].copy_from_slice(b"CGMC0001");
    let hash = Sha256::digest(&old_version[..BODY_BYTES]);
    old_version[BODY_BYTES..].copy_from_slice(&hash);
    assert!(matches!(
        MaintenanceCursor::decode(&old_version, [3; 32]),
        Err(CursorFailure::Corrupt)
    ));
}
#[test]
fn dc_cursor_codec_corruption_and_recreated_root() {
    let cursor = MaintenanceCursor::new([3; 32]);
    let mut bytes = cursor.encode();
    assert!(matches!(
        MaintenanceCursor::decode(&bytes, [4; 32]),
        Err(CursorFailure::DifferentInstallation)
    ));
    bytes[100] ^= 1;
    assert!(matches!(
        MaintenanceCursor::decode(&bytes, [3; 32]),
        Err(CursorFailure::Corrupt)
    ));
}
