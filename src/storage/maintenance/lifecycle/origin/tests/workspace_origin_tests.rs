use super::workspace::frame::{decode as workspace_fact, encode as workspace_frame};
use super::{decode_workspace_output_origin, WorkspaceOriginFacts, WorkspaceOriginPhase};
use sha2::{Digest, Sha256};
use {
    crate::storage::locks::FileIdentity,
    crate::storage::maintenance::collection::budget::CleanupMemory,
};
fn bound() -> WorkspaceOriginFacts {
    let id = FileIdentity::from_fixed_words(1, 2);
    let mut name = [0; 255];
    name[..11].copy_from_slice(b"nodes-0.csv");
    WorkspaceOriginFacts::bound(
        crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding {
            scope: crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope {
                root: id,
                coordination: id,
                registration: id,
                publication_binding: id,
                registry: id,
                incarnation: [3; 32],
            },
            parent: id,
            output: id,
            operation: [4; 32],
            name,
            name_len: 11,
        },
        id,
    )
}
#[test]
fn workspace_control_binds_only_two_exact_names_and_never_complete() {
    let memory = CleanupMemory::new(32768).unwrap();
    let mut fact = bound();
    fact.control = true;
    fact.intended_name[..12].copy_from_slice(b"journal.json");
    fact.intended_name_len = 12;
    let mut frame = workspace_frame(fact);
    assert_eq!(
        decode_workspace_output_origin(&frame, fact.receipt, None, &memory).unwrap(),
        fact
    );
    let mut completed = fact;
    completed.phase = WorkspaceOriginPhase::Complete;
    assert!(workspace_fact(&workspace_frame(completed)).is_none());
    frame[504] = b'/';
    let digest = Sha256::digest(&frame[..992]);
    frame[992..].copy_from_slice(&digest);
    assert!(workspace_fact(&frame).is_none());
    let mut ordinary = workspace_frame(bound());
    ordinary[503] = 1;
    ordinary[504] = b'x';
    let digest = Sha256::digest(&ordinary[..992]);
    ordinary[992..].copy_from_slice(&digest);
    assert!(workspace_fact(&ordinary).is_none());
    let mut bytes = [0; 1025];
    bytes[..1024].copy_from_slice(&workspace_frame(fact));
    assert!(
        decode_workspace_output_origin(&bytes, fact.receipt, Some((0, [0; 32])), &memory).is_err()
    );
}
#[test]
fn workspace_fifo_proof_is_exact_creation_only_and_rejects_other_names() {
    let memory = CleanupMemory::new(32768).unwrap();
    let mut fact = bound();
    fact.fifo = true;
    fact.binding.name = [0; 255];
    fact.binding.name[..12].copy_from_slice(b"writers.fifo");
    fact.binding.name_len = 12;
    let frame = workspace_frame(fact);
    assert_eq!(
        decode_workspace_output_origin(&frame, fact.receipt, None, &memory).unwrap(),
        fact
    );
    for name in [b"reader.fifo".as_slice(), b"..", b"."] {
        let mut foreign = fact;
        foreign.binding.name = [0; 255];
        foreign.binding.name[..name.len()].copy_from_slice(name);
        foreign.binding.name_len = name.len() as u8;
        assert!(workspace_fact(&workspace_frame(foreign)).is_none());
    }
    let mut completed = fact;
    completed.phase = WorkspaceOriginPhase::Complete;
    assert!(workspace_fact(&workspace_frame(completed)).is_none());
    let mut tail = [0; 1025];
    tail[..1024].copy_from_slice(&frame);
    assert!(decode_workspace_output_origin(&tail, fact.receipt, None, &memory).is_err());
    let mut intended = fact;
    intended.intended_name_len = 1;
    intended.intended_name[0] = b'x';
    assert!(workspace_fact(&workspace_frame(intended)).is_none());
}
#[test]
fn workspace_frames_bind_exact_creation_and_completed_bytes() {
    let memory = CleanupMemory::new(32768).unwrap();
    let bound = bound();
    let mut bytes = [0; 2048];
    bytes[..1024].copy_from_slice(&workspace_frame(bound));
    assert_eq!(
        decode_workspace_output_origin(&bytes[..1024], bound.receipt, None, &memory).unwrap(),
        bound
    );
    let mut complete = bound;
    complete.phase = WorkspaceOriginPhase::Complete;
    complete.byte_len = 7;
    complete.payload_sha256 = [8; 32];
    bytes[1024..].copy_from_slice(&workspace_frame(complete));
    assert!(decode_workspace_output_origin(&bytes, bound.receipt, None, &memory).is_err());
    assert_eq!(
        decode_workspace_output_origin(&bytes, bound.receipt, Some((7, [8; 32])), &memory).unwrap(),
        complete
    );
    assert!(
        decode_workspace_output_origin(&bytes, bound.receipt, Some((8, [8; 32])), &memory).is_err()
    );
    for offset in [16, 80, 176, 192, 208, 248, 1024 + 48, 2047] {
        let mut corrupt = bytes;
        corrupt[offset] ^= 1;
        assert!(decode_workspace_output_origin(
            &corrupt,
            bound.receipt,
            Some((7, [8; 32])),
            &memory
        )
        .is_err());
    }
}
#[test]
fn workspace_matching_partial_completion_is_creation_only() {
    let memory = CleanupMemory::new(32768).unwrap();
    let bound = bound();
    let mut complete = bound;
    complete.phase = WorkspaceOriginPhase::Complete;
    complete.byte_len = 10;
    complete.payload_sha256 = [9; 32];
    let mut bytes = [0; 2048];
    bytes[..1024].copy_from_slice(&workspace_frame(bound));
    bytes[1024..].copy_from_slice(&workspace_frame(complete));
    for tail in [1, 96, 217, 1023] {
        assert!(decode_workspace_output_origin(
            &bytes[..1024 + tail],
            bound.receipt,
            None,
            &memory
        )
        .is_err());
        assert_eq!(
            decode_workspace_output_origin(
                &bytes[..1024 + tail],
                bound.receipt,
                Some((10, [9; 32])),
                &memory
            )
            .unwrap(),
            bound
        );
    }
}
