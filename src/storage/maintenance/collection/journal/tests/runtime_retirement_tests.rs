use super::*;
fn leaf() -> RetirementLeaf {
    let id = crate::storage::locks::FileIdentity::from_fixed_words(7, 11);
    RetirementLeaf {
        stage: RetirementStage::AppendIntent,
        source_epoch: 91,
        stage_generation: 0,
        stream_offset: 0,
        key: [0xab; 32],
        directory: id,
        payload: id,
        receipt: id,
        scope: crate::storage::maintenance::lifecycle::admission::RootOriginBinding {
            root: id,
            coordination: id,
            cohort: id,
            publication_binding: id,
            incarnation: [8; 32],
        },
        operation: [9; 32],
        byte_len: 1_000_000,
        digest: [17; 32],
        directory_created: true,
        receipt_digest: [19; 32],
        source_kind: 0,
        source_name: [0; 134],
    }
}
#[test]
fn runtime_leaf_frames_preserve_original_epoch_across_all_progress() {
    let mut l = leaf();
    for stage in [
        RetirementStage::AppendIntent,
        RetirementStage::FrameReady,
        RetirementStage::Detached,
        RetirementStage::PayloadGone,
        RetirementStage::Done,
        RetirementStage::ResetIntent,
    ] {
        l.stage = stage;
        l.stage_generation = (stage as u64) - 1;
        let decoded = RetirementLeaf::decode(&l.encode()).unwrap();
        assert_eq!(decoded, l);
        assert_eq!(decoded.source_epoch, 91);
    }
    l.stage_generation = 0;
    assert_eq!(
        RetirementLeaf::decode(&l.encode()),
        Err(CodecIssue::Transition)
    );
}
#[test]
fn runtime_leaf_temp_address_is_lossless_bound_and_strict() {
    let mut l = leaf();
    l.source_kind = 1;
    l.source_name[..5].copy_from_slice(b".tmp-");
    l.source_name[5..69].copy_from_slice("ab".repeat(32).as_bytes());
    l.source_name[69] = b'-';
    l.source_name[70..].fill(b'7');
    assert_eq!(RetirementLeaf::decode(&l.encode()).unwrap(), l);
    l.source_name[5] = b'c';
    assert_eq!(
        RetirementLeaf::decode(&l.encode()),
        Err(CodecIssue::Corrupt)
    );
}
#[test]
fn runtime_leaf_tombstone_and_corruption_never_alias_new_operation() {
    let l = leaf();
    let mut other = l;
    other.operation[0] ^= 1;
    assert_ne!(l.tombstone(), other.tombstone());
    assert!(l.tombstone().starts_with(b".retired-"));
    let mut bytes = l.encode();
    bytes[72] ^= 1;
    assert_eq!(RetirementLeaf::decode(&bytes), Err(CodecIssue::Corrupt));
}
