use super::*;
use crate::storage::locks::FileIdentity;

fn identity(index: u64) -> FileIdentity {
    FileIdentity::from_fixed_words(7, index)
}

#[test]
fn dc_workspace_control_preserves_fixed_creator_record_bytes() {
    let mut control = WorkspaceControl::building();
    control.phase = WorkspacePhase::Quiescent;
    control.disposition = WorkspaceDisposition::PublishedConsumed;
    control.source_epoch = 5;
    control.admission_epoch = 9;
    control.child_generation = 2;
    control.registered = 3;
    control.closed = 3;
    control.sealed_source = 5;
    control.metadata_seal = [0x22; 32];
    control.metadata_creators[1] = Some(WorkspaceMetadataCreator {
        identity: identity(11),
        operation: [0x11; 32],
        len: 8,
        digest: [0x33; 32],
        receipt: Some(identity(12)),
    });
    let image = control.encode();
    assert_eq!(
        format!("{:x}", Sha256::digest(image)),
        "438adff3dc3dcbe53e4b5b73930c07d216fb67caedd8ca2fe3206e2e4aa0fb84"
    );
    assert_eq!(WorkspaceControl::decode(&image), Ok(control));

    let mut dirty_absence = image;
    dirty_absence[104] = 1;
    assert_eq!(
        WorkspaceControl::decode(&dirty_absence),
        Err(ControlFailure::Version)
    );
    let mut active_with_disposition = image;
    active_with_disposition[8] = WorkspacePhase::Building as u8;
    assert_eq!(
        WorkspaceControl::decode(&active_with_disposition),
        Err(ControlFailure::Sequence)
    );
}

#[test]
fn dc_workspace_binding_preserves_fixed_parent_and_directory_links() {
    let binding = WorkspaceBinding {
        kind: 3,
        root: identity(1),
        owner: identity(2),
        registry: identity(3),
        parent_root: identity(4),
        parent_coordination: identity(5),
        parent_cohort: identity(6),
        publication_binding: identity(7),
        nonce: [0x41; 32],
        parent_nonce: [0x42; 32],
        writers: identity(8),
        origins: identity(9),
        parent_record: Some(identity(10)),
        startup_gate: identity(11),
        created_directories: Some([
            WorkspaceDirectoryIncarnation {
                identity: identity(12),
                nonce: [0x43; 32],
            },
            WorkspaceDirectoryIncarnation {
                identity: identity(13),
                nonce: [0x44; 32],
            },
        ]),
        origins_nonce: [0x45; 32],
    };
    let image = binding.encode();
    assert_eq!(
        format!("{:x}", Sha256::digest(image)),
        "479f3e09aca128fb7262f8fa914f65d643e06bf706208770b05be6fbbffa2f5d"
    );
    assert_eq!(WorkspaceBinding::decode(&image), Ok(binding));

    let mut missing_parent = image;
    missing_parent[9] = 0;
    missing_parent[224..240].fill(0);
    finish(&mut missing_parent);
    assert_eq!(
        WorkspaceBinding::decode(&missing_parent),
        Err(ControlFailure::Version)
    );
    let mut reserved = image;
    reserved[11] = 1;
    finish(&mut reserved);
    assert_eq!(
        WorkspaceBinding::decode(&reserved),
        Err(ControlFailure::Version)
    );
}
