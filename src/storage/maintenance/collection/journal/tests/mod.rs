mod legacy;

use self::legacy::*;
use super::CodecIssue;
use sha2::{Digest, Sha256};
fn receipt() -> ReceiptFacts {
    ReceiptFacts {
        scope: [1; 32],
        directory: [0; 32],
        payload: [0; 32],
        canonical: [0; 32],
        backup: [0; 32],
        record: [2; 32],
        bytes_digest: [0; 32],
        bytes_len: 0,
        source_epoch: 23,
        stage_generation: 0,
        phase: ReceiptPhase::Intent,
        usable_claim: false,
    }
}
fn journal() -> JournalFacts {
    JournalFacts {
        scope: [1; 32],
        source_incarnation: [2; 32],
        private_name: [3; 32],
        journal_incarnation: [4; 32],
        frame_chain: [0; 32],
        next_address: [0; 64],
        source_epoch: 23,
        stage_generation: 0,
        committed_frames: 0,
        disposed_frames: 0,
        phase: JournalPhase::Staging,
        own_epoch_incremented: false,
    }
}
#[test]
fn dc_receipt_crash_states_never_publish_intent_or_origin_only() {
    let mut r = receipt();
    assert!(r.reduce(ReceiptEvent::PublicationSynced).is_err());
    r = r
        .reduce(ReceiptEvent::BindCreated {
            directory: [5; 32],
            payload: [6; 32],
        })
        .unwrap();
    r = r.reduce(ReceiptEvent::StartWriting).unwrap();
    r = r
        .reduce(ReceiptEvent::Completed {
            len: 900,
            digest: [7; 32],
            usable_claim: false,
        })
        .unwrap();
    assert!(!r.usable_claim);
    r = r
        .reduce(ReceiptEvent::PlanRename {
            canonical: [8; 32],
            backup: [9; 32],
        })
        .unwrap();
    assert!(r
        .reduce(ReceiptEvent::CanonicalObserved {
            directory: [99; 32],
            payload: [6; 32]
        })
        .is_err());
    r = r
        .reduce(ReceiptEvent::BackupObserved { directory: [9; 32] })
        .unwrap();
    let rollback = r
        .reduce(ReceiptEvent::BeginRollback)
        .unwrap()
        .reduce(ReceiptEvent::RestoredObserved { directory: [9; 32] })
        .unwrap();
    assert_eq!(rollback.phase, ReceiptPhase::Restored);
    r = r
        .reduce(ReceiptEvent::CanonicalObserved {
            directory: [5; 32],
            payload: [6; 32],
        })
        .unwrap();
    assert_eq!(r.phase, ReceiptPhase::CanonicalMoved);
    r = r.reduce(ReceiptEvent::PublicationSynced).unwrap();
    assert_eq!(r.phase, ReceiptPhase::Published);
    assert!(!r.usable_claim);
    assert_eq!(r.source_epoch, 23);
    assert_eq!(ReceiptFacts::decode(&r.encode()).unwrap(), r);
}
#[test]
fn dc_journal_101_frames_restart_immutable_source_epoch() {
    let mut j = journal();
    for ordinal in 0..257 {
        let leaf = LeafFacts {
            ordinal,
            address: [ordinal as u8; 64],
            incarnation: [5; 32],
            origin_claim: [6; 32],
            bytes_digest: [7; 32],
            len: 900,
        };
        assert_eq!(LeafFacts::decode(&leaf.encode()).unwrap(), leaf);
        assert_eq!(leaf.segment(), ordinal / 16);
        j = j
            .reduce(JournalEvent::Append {
                ordinal,
                frame_digest: Sha256::digest(leaf.encode()).into(),
                next_address: leaf.address,
            })
            .unwrap();
        j = JournalFacts::decode(&j.encode()).unwrap();
        assert_eq!(j.source_epoch, 23);
        assert_eq!(j.committed_frames, ordinal + 1);
    }
    assert!(j
        .reduce(JournalEvent::Append {
            ordinal: 0,
            frame_digest: [0; 32],
            next_address: [0; 64]
        })
        .is_err());
    j = j
        .reduce(JournalEvent::CompleteObserved {
            frames: 257,
            source_epoch: 23,
        })
        .unwrap();
    j = j
        .reduce(JournalEvent::OwnEpochAdvanced {
            before: 23,
            after: 24,
        })
        .unwrap();
    assert_eq!(j.source_epoch, 23);
    assert_eq!(
        j.replay_disposition(None),
        ReplayDisposition::NeedsReprepare
    );
    assert_eq!(
        j.replay_disposition(Some([2; 32])),
        ReplayDisposition::NeedsReprepare
    );
    j = j.reduce(JournalEvent::DetachingRecorded).unwrap();
    assert_eq!(j.replay_disposition(None), ReplayDisposition::NeedsRecovery);
    assert!(j
        .reduce(JournalEvent::PrivateObserved {
            actual_incarnation: [99; 32]
        })
        .is_err());
    j = j
        .reduce(JournalEvent::PrivateObserved {
            actual_incarnation: [2; 32],
        })
        .unwrap();
    for ordinal in 0..257 {
        j = j.reduce(JournalEvent::Disposed { ordinal }).unwrap();
        j = JournalFacts::decode(&j.encode()).unwrap();
    }
    assert_eq!(
        j.reduce(JournalEvent::Finished {
            private_absent: true
        })
        .unwrap()
        .phase,
        JournalPhase::Done
    );
}
#[test]
fn dc_codecs_reject_torn_corrupt_and_reordered_progress() {
    let mut r = receipt().encode();
    r[30] ^= 1;
    assert_eq!(ReceiptFacts::decode(&r), Err(CodecIssue::Corrupt));
    let mut j = journal();
    assert!(j
        .reduce(JournalEvent::CompleteObserved {
            frames: 1,
            source_epoch: 23
        })
        .is_err());
    j = j.reduce(JournalEvent::SourceChanged).unwrap();
    assert_eq!(j.source_epoch, 23);
    assert!(j
        .reduce(JournalEvent::Append {
            ordinal: 0,
            frame_digest: [0; 32],
            next_address: [0; 64]
        })
        .is_err());
    let mut encoded = j.encode();
    encoded[248] ^= 1;
    assert_eq!(JournalFacts::decode(&encoded), Err(CodecIssue::Corrupt));
}
