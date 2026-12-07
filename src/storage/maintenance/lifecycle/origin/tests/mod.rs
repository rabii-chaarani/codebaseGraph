use super::super::{
    codec::{decode, encode},
    files::hash::hash_payload,
    observe::observe_artifact_origin,
    OriginFacts, OriginObservation, OriginPhase, OriginScope, FRAME, PAYLOAD_NAME,
};
use super::OriginWriter;
use std::fs::File;
use std::io::{Seek, SeekFrom, Write};
use {
    crate::storage::locks::FileIdentity,
    crate::storage::maintenance::collection::budget::CleanupMemory,
};
#[test]
fn dc_origin_actual_creation_frames_interrupted_publication_and_torn_prefix() {
    let path = std::env::temp_dir().join(format!(
        "dc-origin-real-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    use {
        crate::storage::layout::create_fresh_reference_root,
        crate::storage::layout::managed::ManagedLayout, crate::storage::locks::open_locked,
        crate::storage::locks::LockMode,
        crate::storage::maintenance::lifecycle::ownership::initialize_fresh_reference_domain,
        crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
        crate::storage::maintenance::lifecycle::ownership::ReferenceMutation,
    };
    std::fs::create_dir_all(&path).unwrap();
    let path = std::fs::canonicalize(path).unwrap();
    let layout = ManagedLayout::new(path.join("storage"));
    let fresh = create_fresh_reference_root(layout.storage_root())
        .unwrap()
        .unwrap();
    layout.ensure_roots().unwrap();
    let writer = open_locked(layout.writer_lock_path(), LockMode::Exclusive).unwrap();
    let domain = ReferenceDomain::managed(&layout).unwrap();
    assert!(initialize_fresh_reference_domain(&domain, &fresh, &writer).unwrap());
    // Consume this non-owning proof before releasing or checking its lender.
    #[allow(clippy::drop_non_drop)]
    drop(writer);
    let mutation = ReferenceMutation::begin_producing(&layout.artifacts_root()).unwrap();
    let mut capability = mutation
        .artifact_root_producer_capability()
        .unwrap()
        .unwrap();
    let lease = crate::storage::maintenance::lifecycle::controls::try_begin_root_publication(
        &mut capability,
    )
    .unwrap()
    .unwrap();
    let root = lease.directory();
    let directory = root.create_directory(b"actual-entry").unwrap();
    let mut payload = directory.create_new(PAYLOAD_NAME).unwrap();
    let key = [17; 32];
    let mut writer = OriginWriter::create(&lease, &directory, &payload, key, true, true).unwrap();
    let memory = CleanupMemory::new(128 * 1024).unwrap();
    let observe =
        |payload: &File| observe_artifact_origin(root, &directory, payload, key, &memory).unwrap();
    assert!(matches!(
        observe(&payload),
        OriginObservation::Observed(OriginFacts {
            phase: OriginPhase::Bound,
            payload_created: true,
            ..
        })
    ));
    writer.writing().unwrap();
    payload
        .write_all(b"actual accepted producer bytes")
        .unwrap();
    payload.sync_all().unwrap();
    let (len, digest) = hash_payload(&payload).unwrap();
    writer.complete(&directory, &payload, len, digest).unwrap();
    assert!(matches!(
        observe(&payload),
        OriginObservation::Observed(OriginFacts {
            phase: OriginPhase::Complete,
            ..
        })
    ));
    let next = OriginFacts {
        phase: OriginPhase::Published,
        ..writer.facts
    };
    writer.file.write_all(&encode(next)[..31]).unwrap();
    writer.file.sync_all().unwrap();
    assert!(matches!(
        observe(&payload),
        OriginObservation::Observed(OriginFacts {
            phase: OriginPhase::Complete,
            torn_tail: true,
            ..
        })
    ));
    writer.file.write_all(b"bad trailing bytes").unwrap();
    writer.file.sync_all().unwrap();
    assert!(matches!(observe(&payload), OriginObservation::Unknown(_)));
    writer.file.set_len(3 * FRAME as u64).unwrap();
    writer.file.seek(SeekFrom::End(0)).unwrap();
    writer.published(&lease, &directory).unwrap();
    assert!(matches!(
        observe(&payload),
        OriginObservation::Observed(OriginFacts {
            phase: OriginPhase::Published,
            ..
        })
    ));
    payload.seek(SeekFrom::Start(0)).unwrap();
    payload.write_all(b"X").unwrap();
    payload.sync_all().unwrap();
    assert_eq!(
        observe(&payload),
        OriginObservation::Unknown("origin_payload_integrity_changed")
    );
    // Consume this non-owning proof before releasing or checking its lender.
    #[allow(clippy::drop_non_drop)]
    drop(writer);
    drop(payload);
    drop(directory);
    drop(lease);
    // Consume this non-owning proof before releasing or checking its lender.
    #[allow(clippy::drop_non_drop)]
    drop(capability);
    drop(mutation);
    std::fs::remove_dir_all(path).unwrap();
}
#[test]
fn dc_origin_frames_fail_closed_on_wrong_key_scope_identity_and_extra_bytes() {
    let id = FileIdentity::from_fixed_words(1, 2);
    let facts = OriginFacts {
        scope: OriginScope {
            root: id,
            coordination: id,
            cohort: id,
            publication_binding: id,
            selector: id,
            incarnation: [1; 32],
        },
        key: [2; 32],
        operation_nonce: [3; 32],
        directory: id,
        payload: id,
        receipt: id,
        directory_created: true,
        payload_created: true,
        phase: OriginPhase::Bound,
        byte_len: 0,
        payload_sha256: [0; 32],
        payload_nonce: [4; 32],
        payload_stamp: None,
        torn_tail: false,
    };
    let image = encode(facts);
    assert_eq!(decode(&image), Some(facts));
    for offset in [
        0, 8, 16, 24, 25, 32, 64, 96, 128, 208, 224, 240, 264, 480, 511,
    ] {
        let mut corrupt = image;
        corrupt[offset] ^= 0x80;
        assert_eq!(decode(&corrupt), None);
    }
}
