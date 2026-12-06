use super::*;
use crate::storage::maintenance::collection::budget::CleanupMemory;

#[test]
fn dc_control_codec_reserves_before_bytes_and_preserves_full_intended_slot() {
    let capacity = 2 * SLOT_BYTES + INTENT_BYTES + COMMIT_BYTES;
    let memory = CleanupMemory::new(capacity + 1024).unwrap();
    let baseline = memory.used();
    // The account's own exact allocation and caller's bookkeeping floor
    // share this ceiling; neither is available again to buffer reserves.
    let floor = memory
        .reserve(memory.limit() - baseline - capacity)
        .unwrap();
    let mut old = memory
        .reserve(SLOT_BYTES)
        .unwrap()
        .bytes(SLOT_BYTES)
        .unwrap();
    let mut next = memory
        .reserve(SLOT_BYTES)
        .unwrap()
        .bytes(SLOT_BYTES)
        .unwrap();
    let mut intent = memory
        .reserve(INTENT_BYTES)
        .unwrap()
        .bytes(INTENT_BYTES)
        .unwrap();
    let mut commit = memory
        .reserve(COMMIT_BYTES)
        .unwrap()
        .bytes(COMMIT_BYTES)
        .unwrap();
    let nonce = [17; 32];
    let old_fact = encode_slot(old.as_mut_slice(), &nonce, 12, b"old").unwrap();
    let next_fact = encode_slot(next.as_mut_slice(), &nonce, 13, b"complete next payload").unwrap();
    let current = CommitFact {
        generation: 12,
        active: 0,
        slot_digest: old_fact.digest,
    };
    encode_commit(commit.as_mut_slice(), &nonce, current).unwrap();
    assert_eq!(decode_commit(commit.as_slice(), &nonce).unwrap(), current);
    let fact = encode_intent(intent.as_mut_slice(), &nonce, current, next.as_slice()).unwrap();
    assert_eq!(&intent.as_slice()[96..96 + SLOT_BYTES], next.as_slice());
    assert_eq!(fact.after, next_fact.generation);
    assert_eq!(memory.used(), memory.limit());
    assert!(memory.reserve(1).is_err());
    drop((old, next, intent, commit, floor));
    assert_eq!(memory.used(), baseline);
}

#[test]
fn dc_control_independent_regions_recover_every_partial_write_cut() {
    let nonce = [21; 32];
    let mut old = [0; SLOT_BYTES];
    let mut next = [0; SLOT_BYTES];
    let old_slot = encode_slot(&mut old, &nonce, 3, b"old committed value").unwrap();
    let next_slot = encode_slot(&mut next, &nonce, 4, b"new exact reconstructible value").unwrap();
    let current = CommitFact {
        generation: 3,
        active: 0,
        slot_digest: old_slot.digest,
    };
    let mut old_commit = [0; COMMIT_BYTES];
    encode_commit(&mut old_commit, &nonce, current).unwrap();
    let mut intent = [0; INTENT_BYTES];
    let i = encode_intent(&mut intent, &nonce, current, &next).unwrap();
    let mut selector = [0; SELECTOR_BYTES];
    selector[..COMMIT_BYTES].copy_from_slice(&old_commit);
    for cut in 0..=INTENT_BYTES {
        selector[COMMIT_BYTES..].fill(0);
        selector[COMMIT_BYTES..COMMIT_BYTES + cut].copy_from_slice(&intent[..cut]);
        // Writing the independent Intent can NEVER destroy old Commit.
        assert_eq!(
            decode_commit(&selector[..COMMIT_BYTES], &nonce).unwrap(),
            current
        );
        let observed = decode_intent(&selector[COMMIT_BYTES..], &nonce).ok();
        let step = recovery_step(Some(current), observed, [Some(old_slot), None]);
        assert_eq!(
            step,
            if observed.is_some() {
                RecoveryStep::RewriteIntendedSlot(i)
            } else {
                RecoveryStep::Committed(current)
            }
        );
    }
    for cut in 0..=SLOT_BYTES {
        let mut partial = [0; SLOT_BYTES];
        partial[..cut].copy_from_slice(&next[..cut]);
        let slot = decode_slot(&partial, &nonce).ok();
        assert_eq!(
            recovery_step(Some(current), Some(i), [Some(old_slot), slot]),
            if slot == Some(next_slot) {
                RecoveryStep::CommitIntendedSlot(i)
            } else {
                RecoveryStep::RewriteIntendedSlot(i)
            }
        );
    }
    let final_commit = CommitFact {
        generation: 4,
        active: 1,
        slot_digest: next_slot.digest,
    };
    let mut commit = [0; COMMIT_BYTES];
    encode_commit(&mut commit, &nonce, final_commit).unwrap();
    selector[COMMIT_BYTES..].copy_from_slice(&intent);
    for cut in 0..=COMMIT_BYTES {
        selector[..COMMIT_BYTES].copy_from_slice(&old_commit);
        selector[..cut].copy_from_slice(&commit[..cut]);
        assert_eq!(decode_intent(&selector[COMMIT_BYTES..], &nonce).unwrap(), i);
        let observed = decode_commit(&selector[..COMMIT_BYTES], &nonce).ok();
        let step = recovery_step(observed, Some(i), [Some(old_slot), Some(next_slot)]);
        assert_eq!(
            step,
            if observed == Some(final_commit) {
                RecoveryStep::Committed(final_commit)
            } else {
                RecoveryStep::CommitIntendedSlot(i)
            }
        );
    }
}

#[test]
fn dc_control_invalid_witnesses_and_unrelated_generations_stay_unknown() {
    let nonce = [9; 32];
    let mut slot = [0; SLOT_BYTES];
    let s = encode_slot(&mut slot, &nonce, u64::MAX, b"last version").unwrap();
    let c = CommitFact {
        generation: u64::MAX,
        active: 0,
        slot_digest: s.digest,
    };
    let mut intent = [0; INTENT_BYTES];
    assert_eq!(
        encode_intent(&mut intent, &nonce, c, &slot),
        Err(ControlFailure::Sequence)
    );
    assert_eq!(
        decode_slot(&slot, &[8; 32]),
        Err(ControlFailure::Incarnation)
    );
    for index in [0, 7, 8, 39, 40, 55, 56, SLOT_BYTES - 1] {
        let mut corrupt = slot;
        corrupt[index] ^= 1;
        assert!(decode_slot(&corrupt, &nonce).is_err());
    }
    assert_eq!(
        recovery_step(None, None, [Some(s), Some(s)]),
        RecoveryStep::Unknown
    );
    let foreign = CommitFact {
        generation: 99,
        active: 0,
        slot_digest: s.digest,
    };
    let i = IntentFact {
        before: 7,
        after: 8,
        target: 1,
        slot_digest: s.digest,
    };
    assert_eq!(
        recovery_step(Some(foreign), Some(i), [Some(s), Some(s)]),
        RecoveryStep::Unknown
    );
    assert_eq!(
        decode_slot(&slot[..SLOT_BYTES - 1], &nonce),
        Err(ControlFailure::Size)
    );
    let mut too_small = [0; SLOT_BYTES - 1];
    assert_eq!(
        encode_slot(&mut too_small, &nonce, 0, b""),
        Err(ControlFailure::Size)
    );
}
