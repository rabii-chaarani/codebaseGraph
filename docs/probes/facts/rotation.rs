use super::storage::maintenance::cursor::{CursorAddress, MaintenanceCursor, WorkCategory};

const CATEGORIES: [WorkCategory; 8] = [
    WorkCategory::Canonical,
    WorkCategory::TemporaryOrBackup,
    WorkCategory::Run,
    WorkCategory::Phase,
    WorkCategory::Generation,
    WorkCategory::LegacyNative,
    WorkCategory::LegacySnapshot,
    WorkCategory::DefaultDirect,
];
fn address(n: u8) -> CursorAddress {
    let mut bytes = [0u8; 64];
    bytes[63] = n;
    CursorAddress::from_short(bytes)
}
pub fn cursor_checks() -> usize {
    let mut cursor = MaintenanceCursor::new([3; 32]);
    let mut seen = [[false; 4]; 8];
    for _ in 0..32 {
        cursor = MaintenanceCursor::decode(&cursor.encode(), [3; 32]).unwrap();
        let mut selection = cursor.selection();
        for category in CATEGORIES.iter().rev() {
            for n in (0..4).rev() {
                selection.observe(*category, address(n));
            }
        }
        let (category, candidate) = selection.selected().unwrap();
        let index = category as usize;
        let n = candidate.0[63] as usize;
        assert!(!seen[index][n]);
        seen[index][n] = true;
        cursor.inspected(category, candidate);
    }
    assert!(seen.iter().flatten().all(|x| *x));
    corruptions(cursor)
}
fn corruptions(cursor: MaintenanceCursor) -> usize {
    let bytes = cursor.encode();
    for index in 0..bytes.len() {
        let mut invalid = bytes;
        invalid[index] ^= 1;
        assert!(MaintenanceCursor::decode(&invalid, [3; 32]).is_err());
    }
    bytes.len()
}
