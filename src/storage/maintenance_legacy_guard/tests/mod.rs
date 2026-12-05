use super::*;
use std::sync::Arc;
fn fixture() -> PathBuf {
    let mut nonce = [0; 16];
    getrandom::fill(&mut nonce).unwrap();
    let path =
        std::env::temp_dir().join(format!("dc-legacy-use-{:032x}", u128::from_le_bytes(nonce)));
    std::fs::create_dir_all(path.join(".codebaseGraph/native-staging")).unwrap();
    path
}
#[test]
fn dc_legacy_staging_retains_actual_shared_gate_through_arc_result_lifetime() {
    fn send_sync<T: Send + Sync>() {}
    send_sync::<LegacyStagingProducerGuard>();
    let repo = fixture();
    let staging = repo.join(".codebaseGraph/native-staging");
    let guard = Arc::new(before_staging_producer(&staging).unwrap().unwrap());
    let result = guard.clone();
    drop(guard);
    let gate = staging
        .parent()
        .unwrap()
        .join(std::str::from_utf8(STAGING_GATE).unwrap());
    assert!(locks::try_open_existing_locked(&gate, LockMode::Exclusive)
        .unwrap()
        .is_none());
    drop(result);
    assert!(locks::try_open_existing_locked(&gate, LockMode::Exclusive)
        .unwrap()
        .is_some());
    std::fs::remove_dir_all(repo).unwrap();
}
#[test]
fn dc_legacy_staging_custom_root_is_not_enrolled_or_created() {
    let repo = fixture();
    let custom = repo.join("custom");
    assert!(before_staging_producer(&custom).unwrap().is_none());
    assert!(!custom.exists());
    std::fs::remove_dir_all(repo).unwrap();
}
#[test]
fn dc_legacy_staging_closed_record_refuses_new_actual_producer() {
    let repo = fixture();
    let state_path = repo.join(".codebaseGraph");
    let staging = state_path.join("native-staging");
    drop(before_staging_producer(&staging).unwrap());
    let gate_path = state_path.join(std::str::from_utf8(STAGING_GATE).unwrap());
    let gate = locks::open_locked(&gate_path, LockMode::Exclusive).unwrap();
    let owner = locks::open_locked(
        state_path.join(std::str::from_utf8(STAGING_OWNER).unwrap()),
        LockMode::Exclusive,
    )
    .unwrap();
    owner.initialize_creation_incarnation([9; 32]).unwrap();
    let state_file = std::fs::OpenOptions::new()
        .create_new(true)
        .read(true)
        .write(true)
        .open(state_path.join(std::str::from_utf8(STAGING_STATE).unwrap()))
        .unwrap();
    let mut cache = [0; 256];
    cache[..14].copy_from_slice(b"native-staging");
    let binding = Binding {
        kind: LegacyScopeKind::NativeStaging,
        root: locks::path_identity(&state_path).unwrap(),
        gate: gate.identity().unwrap(),
        state: locks::file_identity(&state_file).unwrap(),
        owner: owner.identity().unwrap(),
        nonce: gate.coordination_incarnation().unwrap().unwrap(),
        owner_nonce: owner.coordination_incarnation().unwrap().unwrap(),
        key: [0; 64],
        database: [0; 256],
        database_len: 0,
        cache,
        cache_len: 14,
        repository: locks::path_identity(&repo).unwrap(),
    };
    let member = locks::path_identity(&staging).unwrap();
    let record = Record {
        phase: LegacyPhase::Preparing,
        version: 2,
        member,
        database: None,
        manifest: None,
        cache: member,
        root_use: binding.gate,
        confirmation: [1; 32],
        job: [2; 32],
        member_name: [0; 128],
        member_len: 0,
        freeze_cache: false,
        operator_generation: 3,
        operator_pending: false,
        pending_source_stamp: None,
        root_default_source: None,
    };
    let mut slot = [0; codec::SLOT_BYTES];
    let fact = codec::encode_slot(&mut slot, &binding.nonce, 2, &record.encode()).unwrap();
    let mut selector = [0; codec::SELECTOR_BYTES];
    codec::encode_commit(
        &mut selector[..codec::COMMIT_BYTES],
        &binding.nonce,
        codec::CommitFact {
            generation: 2,
            active: 0,
            slot_digest: fact.digest,
        },
    )
    .unwrap();
    use std::io::{Seek, SeekFrom, Write};
    let mut file = &state_file;
    file.write_all(&binding.encode()).unwrap();
    file.write_all(&slot).unwrap();
    file.seek(SeekFrom::Start(SELECTOR)).unwrap();
    file.write_all(&selector).unwrap();
    file.sync_all().unwrap();
    drop((gate, owner));
    assert!(before_staging_producer(&staging).is_err());
    std::fs::remove_dir_all(repo).unwrap();
}
