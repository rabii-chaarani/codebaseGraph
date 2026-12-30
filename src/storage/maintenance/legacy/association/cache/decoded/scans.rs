use super::*;
use crate::artifact_store::tests::frames::pack;
use std::cell::Cell;

mod counting;
struct Counting(Vec<u8>, Cell<u64>);
#[test]
fn repeated_joins_require_only_one_decode_per_scan() {
    let bytes: Vec<u8> = (0..300_000u32).flat_map(u32::to_le_bytes).collect();
    let source = Counting(pack(&bytes), Cell::new(0));
    let memory = CleanupMemory::new(4 * 1024 * 1024).unwrap();
    let stopped = Cell::new(false);
    let cancel = || stopped.get();
    let spool = Spool::open(&source, &memory, &cancel).unwrap().unwrap();
    // Alternate far-apart offsets including an unaligned page crossing.
    for at in [bytes.len() - 8, 0, PAGE - 1, 0]
        .into_iter()
        .cycle()
        .take(1024)
    {
        let mut value = [0; 8];
        assert_eq!(spool.read_at(at as u64, &mut value).unwrap(), 8);
        assert_eq!(value, bytes[at..at + 8]);
    }
    // One four-byte probe and one full sequential pass over the wire.
    assert_eq!(source.1.get(), source.len() + 4);
    stopped.set(true);
    assert_eq!(spool.read_at(0, &mut [0]), Err(ValidationIssue::Cancelled));
}
