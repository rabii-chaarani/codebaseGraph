use super::*;
use crate::artifact_store::tests::frames::pack;
use crate::storage::maintenance::legacy::association::Slice;
use std::cell::Cell;

#[test]
fn decoded_spans_replay_across_pages_without_new_descriptors() {
    let mut bytes = Vec::new();
    for i in 0..60000u32 {
        bytes.extend_from_slice(&i.to_le_bytes());
    }
    let memory = CleanupMemory::new(4 * 1024 * 1024).unwrap();
    let wire = pack(&bytes);
    let physical = Slice(&wire);
    let stopped = Cell::new(false);
    let cancel = || stopped.get();
    let view = Decoded::replay(&physical, &memory, &cancel)
        .unwrap()
        .unwrap();
    assert_eq!(view.len(), bytes.len() as u64);
    for start in [PAGE - 13, 2 * PAGE, 0, bytes.len() - 90, PAGE - 20] {
        let mut result = [0; 90];
        let mut count = 0;
        while count < result.len() {
            let got = view
                .read_at((start + count) as u64, &mut result[count..])
                .unwrap();
            assert_ne!(got, 0);
            count += got;
        }
        assert_eq!(result, bytes[start..start + 90]);
    }
    stopped.set(true);
    assert!(view.read_at(0, &mut [0]).is_err());
}

#[test]
fn validation_rejects_suffix_and_honors_memory_limit() {
    let small = CleanupMemory::new(PAGE).unwrap();
    let large = CleanupMemory::new(4 * 1024 * 1024).unwrap();
    let data = pack(b"{}");
    assert!(Spool::open(&Slice(&data), &small, &|| false).is_err());
    assert!(Spool::open(&Slice(&data.repeat(2)), &large, &|| false).is_err());
    assert!(
        Spool::open(&Slice(b"{\"format_version\":2}"), &small, &|| false)
            .unwrap()
            .is_none()
    );
}

mod failure;
