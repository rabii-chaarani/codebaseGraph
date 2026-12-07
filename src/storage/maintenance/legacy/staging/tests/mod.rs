pub(super) mod fixtures;

use super::*;
use crate::api::{execute_materialization, MaterializeOptions};
struct FixtureReplay(Vec<StagingReplayEvent>);
impl ReplayStagingCertificates for FixtureReplay {
    fn replay(
        &self,
        emit: &mut dyn FnMut(StagingReplayEvent) -> Result<(), StagingIssue>,
    ) -> Result<(), StagingIssue> {
        for event in &self.0 {
            emit(*event)?;
        }
        Ok(())
    }
}
#[test]
fn dc_staging_actual_public_copy_json_csv_profiles_and_streamed_certificates() {
    let base = std::env::temp_dir().join(format!(
        "dc-staging-actual-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(base.join("src")).unwrap();
    let base = std::fs::canonicalize(base).unwrap();
    std::fs::write(base.join("src/lib.rs"), "pub fn alpha(x:i64)->i64{x+1}\n").unwrap();
    let storage = base.join(".codebaseGraph/storage");
    let options = MaterializeOptions {
        source_root: Some(base.clone()),
        storage_root: Some(storage.clone()),
        mode: "full".into(),
        parallel: false,
        use_git: false,
        ..MaterializeOptions::default()
    };
    execute_materialization(&options).unwrap();
    let copied = copy_public_orphan_staging_fixture(&base, &storage).unwrap();
    let legacy = copied.directory;
    let count = copied.payloads.len() as u64;
    assert!(count > 10);
    assert!(!legacy.join("graph.ldb").exists());
    assert!(!legacy.join("manifest.json").exists());
    let parent =
        RootedDirectory::open_readonly_root(&legacy, locks::path_identity(&legacy).unwrap())
            .unwrap();
    let memory = CleanupMemory::new(16 * 1024 * 1024).unwrap();
    let baseline = memory.used();
    let mut validated = 0;
    let mut rows = 0;
    let mut entries: Vec<_> = std::fs::read_dir(&legacy)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_str().unwrap().to_owned())
        .collect();
    entries.sort();
    // Fixture-only independent oracle storage, never a production witness registry.
    let mut replay = FixtureReplay(Vec::new());
    for name in &entries {
        let mut chain = [0u8; 32];
        let mut emitted = 0;
        let cert = validate_staging_payload(
            &parent,
            name.as_bytes(),
            [7; 32],
            &memory,
            &|| false,
            &mut |row| {
                let mut bytes = [0; STAGING_ROW_BYTES];
                row.encode(&mut bytes);
                assert!(StagingRowWitness::decode(&bytes).is_ok());
                extend_chain(&mut chain, &bytes);
                emitted += 1;
                Ok(())
            },
        )
        .unwrap_or_else(|e| panic!("actual producer profile {name}: {e:?}"));
        assert_eq!(cert.rows, emitted);
        assert_eq!(cert.witness_chain, chain);
        let mut bytes = [0; STAGING_PAYLOAD_BYTES];
        cert.encode(&mut bytes);
        assert_eq!(
            StagingPayloadCertificate::decode(&bytes)
                .unwrap()
                .certificate_digest(),
            cert.certificate_digest()
        );
        let mut projection =
            StagingProjection::new(&parent, name.as_bytes(), [7; 32], &memory).unwrap();
        let mut projected_rows = Vec::new();
        let mut final_cert = None;
        loop {
            let Some(batch) = projection.advance(&parent, &memory, &|| false).unwrap() else {
                break;
            };
            assert!(
                projection.advance(&parent, &memory, &|| false).is_err(),
                "unacknowledged segment cannot advance"
            );
            for row in batch.rows.iter().flatten() {
                projected_rows.push(*row);
            }
            if let Some(cert) = batch.certificate {
                final_cert = Some(cert);
            }
            let mut checkpoint = [0; STAGING_CHECKPOINT_BYTES];
            batch.checkpoint.encode(&mut checkpoint);
            let restored = StagingProjectionCheckpoint::decode(&checkpoint).unwrap();
            assert_eq!(restored.digest(), batch.checkpoint.digest());
            std::fs::write(legacy.join(".fixture-progress"), checkpoint).unwrap();
            projection.acknowledge(restored.digest()).unwrap();
            drop(batch);
            // Every acknowledged boundary survives a fresh job object; no
            // prefix parse, payload-sized list, or sha2 layout is persisted.
            drop(projection);
            projection = StagingProjection::restore(&parent, restored, [7; 32], &memory).unwrap();
        }
        let projected = final_cert.unwrap();
        assert_eq!(projected.certificate_digest(), cert.certificate_digest());
        assert_eq!(projected_rows.len() as u64, cert.rows);
        drop(projection);
        replay.0.push(StagingReplayEvent::Payload(projected));
        replay
            .0
            .extend(projected_rows.into_iter().map(StagingReplayEvent::Row));
        replay.0.push(StagingReplayEvent::EndPayload);
        validated += 1;
        rows += cert.rows;
    }
    assert_eq!(validated, count);
    assert!(rows > 30);
    assert_eq!(memory.used(), baseline);
    let association = associate_staging_bundle(
        &parent,
        &base,
        [7; 32],
        &replay,
        512,
        &memory,
        &|| false,
        &|| Ok(()),
    )
    .expect("actual orphan COPY bundle full source/endpoint/support association");
    assert_eq!(association.payload_count(), count);
    assert_eq!(association.row_count(), rows);
    let mut proof = [0; 512];
    association.encode(&mut proof);
    assert_eq!(
        StagingAssociation::decode(&proof)
            .unwrap()
            .certificate_set_digest(),
        association.certificate_set_digest()
    );
    assert!(
        associate_staging_bundle(
            &parent,
            base.parent().unwrap(),
            [7; 32],
            &replay,
            512,
            &memory,
            &|| false,
            &|| Ok(())
        )
        .is_err(),
        "same schemas with substituted repository source are not associated"
    );
    let mut incomplete = FixtureReplay(replay.0.clone());
    let end = incomplete
        .0
        .iter()
        .position(|e| matches!(e, StagingReplayEvent::EndPayload))
        .unwrap();
    incomplete.0.drain(..=end);
    assert!(
        associate_staging_bundle(
            &parent,
            &base,
            [7; 32],
            &incomplete,
            512,
            &memory,
            &|| false,
            &|| Ok(())
        )
        .is_err(),
        "missing cross-file certificate cannot cover the real directory"
    );
    assert_eq!(memory.used(), baseline);
    let file = legacy.join("file.json");
    let original = std::fs::read(&file).unwrap();
    let mut row: serde_json::Value = serde_json::from_slice(&original).unwrap();
    row[0]["id"] = serde_json::Value::String("File:00000000000000000000".into());
    std::fs::write(&file, serde_json::to_vec(&row).unwrap()).unwrap();
    assert!(matches!(
        validate_staging_payload(
            &parent,
            b"file.json",
            [7; 32],
            &memory,
            &|| false,
            &mut |_| Ok(())
        ),
        Err(StagingIssue::Unknown)
    ));
    std::fs::write(&file, &original).unwrap();
    assert_eq!(
        validate_staging_payload(
            &parent,
            b"file.json",
            [7; 32],
            &memory,
            &|| true,
            &mut |_| panic!("cancel must not emit")
        )
        .err(),
        Some(StagingIssue::Cancelled)
    );
    let tiny = CleanupMemory::new(128).unwrap();
    assert!(matches!(
        validate_staging_payload(
            &parent,
            b"file.json",
            [7; 32],
            &tiny,
            &|| false,
            &mut |_| panic!("cap before IO/emit")
        ),
        Err(StagingIssue::Resource(_))
    ));
    std::fs::remove_dir_all(base).unwrap();
}
#[test]
fn dc_staging_filenames_select_only_exact_known_profiles() {
    assert!(staging_profile(b"file.json").is_some());
    assert_eq!(staging_profile(b"file__000001.json").unwrap().chunk, 1);
    assert!(staging_profile(b"file__000000.json").is_none());
    assert!(staging_profile(b"../file.json").is_none());
    assert!(staging_profile(b"foreign.json").is_none());
    assert!(staging_profile(b"from_contains__repository__contains.csv").is_some());
    assert!(staging_profile(b"to_contains__contains__file__000001.csv").is_some());
}

#[test]
fn dc_staging_wire_keeps_canonical_chunk_and_reserved_association_bytes() {
    let highest = staging_profile(b"file__18446744073709551615.json").unwrap();
    assert_eq!(highest.chunk, u64::MAX);
    assert!(staging_profile(b"file__18446744073709551616.json").is_none());
    assert!(staging_profile(b"file__0000001.json").is_none());

    let association = StagingAssociation {
        root: FileIdentity::from_fixed_words(11, 12),
        repository: FileIdentity::from_fixed_words(15, 16),
        source_context: [23; 32],
        summary: ReplaySummary {
            payloads: 2,
            rows: 3,
            digest: [27; 32],
        },
    };
    let mut proof = [0; 512];
    association.encode(&mut proof);
    assert!(StagingAssociation::decode(&proof).is_ok());
    proof[136] = 1;
    finish(&mut proof);
    assert!(matches!(
        StagingAssociation::decode(&proof),
        Err(StagingIssue::Unknown)
    ));
}

#[test]
fn dc_staging_projection_rejects_the_other_connector_role() {
    let fixture = crate::storage::maintenance::lifecycle::admission::tests::Fixture::new();
    let directory = fixture.target.state_root.join("native-staging");
    std::fs::create_dir(&directory).unwrap();
    let path = directory.as_path();
    let name = "from_contains__repository__contains.csv";
    let bytes = |role| {
        format!("from_id,to_id,role\r\nRepository:0123456789abcdef0123,edge:0123456789abcdef0123,{role}\r\n")
    };
    let root =
        RootedDirectory::open_readonly_root(path, locks::path_identity(path).unwrap()).unwrap();
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    std::fs::write(path.join(name), bytes("source")).unwrap();
    let mut good = StagingProjection::new(&root, name.as_bytes(), [7; 32], &memory).unwrap();
    assert!(good
        .advance(&root, &memory, &|| false)
        .unwrap()
        .unwrap()
        .rows[0]
        .is_some());
    drop(good);
    std::fs::write(path.join(name), bytes("target")).unwrap();
    let mut wrong = StagingProjection::new(&root, name.as_bytes(), [7; 32], &memory).unwrap();
    assert!(matches!(
        wrong.advance(&root, &memory, &|| false),
        Err(StagingIssue::Unknown)
    ));
}

#[test]
fn dc_staging_replay_rejects_a_matching_chain_with_wrong_row_ordinal() {
    let fixture = crate::storage::maintenance::lifecycle::admission::tests::Fixture::new();
    let path = fixture.target.state_root.join("native-staging");
    std::fs::create_dir(&path).unwrap();
    let name = "from_contains__repository__contains.csv";
    std::fs::write(path.join(name), b"from_id,to_id,role\r\nRepository:0123456789abcdef0123,edge:0123456789abcdef0123,source\r\n").unwrap();
    let root =
        RootedDirectory::open_readonly_root(&path, locks::path_identity(&path).unwrap()).unwrap();
    let memory = CleanupMemory::new(1024 * 1024).unwrap();
    let mut row = None;
    let context = [7; 32];
    let mut certificate = validate_staging_payload(
        &root,
        name.as_bytes(),
        context,
        &memory,
        &|| false,
        &mut |value| {
            row = Some(*value);
            Ok(())
        },
    )
    .unwrap();
    let mut row = row.unwrap();
    let replay = FixtureReplay(vec![
        StagingReplayEvent::Payload(certificate),
        StagingReplayEvent::Row(row),
        StagingReplayEvent::EndPayload,
    ]);
    assert_eq!(
        replay_checked(&root, context, &replay, &memory, &|| false, &mut |_| Ok(()))
            .unwrap()
            .rows,
        1
    );
    row.ordinal = 2;
    let mut bytes = [0; STAGING_ROW_BYTES];
    row.encode(&mut bytes);
    certificate.witness_chain = [0; 32];
    extend_chain(&mut certificate.witness_chain, &bytes);
    let replay = FixtureReplay(vec![
        StagingReplayEvent::Payload(certificate),
        StagingReplayEvent::Row(row),
        StagingReplayEvent::EndPayload,
    ]);
    assert!(matches!(
        replay_checked(&root, context, &replay, &memory, &|| false, &mut |_| Ok(())),
        Err(StagingIssue::Unknown)
    ));
}
