//! Historical bytes exercise the retained transaction protocols. All authority
//! comes from actual storage sessions, creation leases and registered outputs.
use super::*;
use crate::storage::maintenance::{
    historical,
    lifecycle::{controls, origin, ownership::ReferenceMutation},
};
use std::io::Write;

pub(super) fn storage(root: &FixtureRoot) -> PathBuf {
    root.path().join(".codebaseGraph/storage")
}

pub(super) fn install(root: &FixtureRoot) -> Result<(), String> {
    operations::install(root)?;
    publish(root).map_err(|e| e.to_string())
}

pub(super) fn materialize(
    root: &FixtureRoot,
    mode: &str,
) -> Result<NativeSyntaxMaterializationResponse, String> {
    // Keep the predecessor live across the syntax writer's postcommit retirement.
    let store = ManagedStore::new(ManagedLayout::new(storage(root)));
    let _protected = store.open_read().unwrap();
    let result = operations::materialize(root, mode)?;
    publish(root).map_err(|e| e.to_string())?;
    Ok(result)
}

pub(super) fn publish(root: &FixtureRoot) -> Result<(), crate::error::NativeError> {
    let layout = ManagedLayout::new(storage(root));
    let store = ManagedStore::new(layout.clone());
    let session = store.begin_write()?;
    let mut files = serde_json::Map::new();
    for path in ["src/stable.rs", "src/lib.rs"] {
        let bytes = fs::read(root.path().join(path))?;
        let key = format!("{:x}", Sha256::digest(&bytes));
        let directory = layout.artifacts_root().join(&key[..2]).join(&key);
        if !directory.exists() {
            register(&layout.artifacts_root(), &key, false);
        }
        assert!(active_origin_matches_payload(&directory, &key));
        files.insert(path.into(),json!({"path":path,"language":"rust","partition_id":key,"content_hash":key,"artifact_key":key}));
    }
    fs::write(session.candidate_db_path(), b"historical storage fixture")?;
    let manifest =
        json!({"schema_version":5,"ontology":"code","parser_version":"fixture","files":files});
    fs::write(
        session.candidate_manifest_path(),
        serde_json::to_vec(&manifest)?,
    )?;
    commit(&store, session)
}

fn commit(
    store: &ManagedStore,
    mut session: crate::storage::managed::ManagedWriteSession,
) -> Result<(), crate::error::NativeError> {
    let publication = session.publish_with_stats_typed(&crate::protocol::GraphSummary::default())?;
    let read = store.open_read()?;
    assert_eq!(read.generation_id, publication.generation_id);
    crate::storage::seal_fixture(store.layout(), &session, &read.generation_id)?;
    session.finish_without_cleanup();
    Ok(())
}

/// The legacy association validator requires a complete historical pair and
/// its original matching cache set, including path-dependent identifiers.
pub(super) fn historical_generation(root: &FixtureRoot) {
    let store = ManagedStore::new(ManagedLayout::new(storage(root)));
    let session = store.begin_write().unwrap();
    historical::install(
        root.path(),
        &store.layout().artifacts_root(),
        &session.candidate_db_path(),
        &session.candidate_manifest_path(),
    );
    commit(&store, session).unwrap();
}

pub(super) fn register(artifacts: &Path, key: &str, temporary: bool) {
    let mutation = ReferenceMutation::begin_producing(artifacts).unwrap();
    let mut capability = mutation
        .artifact_root_producer_capability()
        .unwrap()
        .unwrap();
    let lease = controls::try_begin_root_publication(&mut capability)
        .unwrap()
        .unwrap();
    let root = lease.directory();
    let directory = if temporary {
        root.create_directory(format!(".tmp-{key}-{:064x}", 1).as_bytes())
            .unwrap()
    } else {
        let shard = &key.as_bytes()[..2];
        let parent = match root.create_directory(shard) {
            Ok(dir) => dir,
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                root.open_directory(shard).unwrap()
            }
            Err(error) => panic!("create historical shard: {error}"),
        };
        parent.create_directory(key.as_bytes()).unwrap()
    };
    let mut payload = directory.create_new(origin::PAYLOAD_NAME).unwrap();
    let bytes = std::array::from_fn(|i| u8::from_str_radix(&key[i * 2..i * 2 + 2], 16).unwrap());
    let mut origin =
        origin::OriginWriter::create(&lease, &directory, &payload, bytes, true, true).unwrap();
    origin.writing().unwrap();
    payload.write_all(&historical::cache_bytes()).unwrap();
    payload.sync_all().unwrap();
    let (len, digest) = origin::hash_payload(&payload).unwrap();
    origin.complete(&directory, &payload, len, digest).unwrap();
    if !temporary {
        origin
            .into_publication()
            .unwrap()
            .published(&lease, &directory)
            .unwrap();
    }
}

pub(super) fn staging(root: &FixtureRoot, path: &Path, registered: bool) -> usize {
    let mut count = 0;
    for number in 0..2 {
        let parent = path.join(format!("batch-{number}"));
        if registered {
            let output = controls::WorkspaceCreatedDirectory::create_new(&parent)
                .unwrap()
                .unwrap();
            origin::record_created_workspace_directory(&output).unwrap();
        } else {
            fs::create_dir(&parent).unwrap();
        }
        count += staging_files(root, &parent, registered);
    }
    count
}

pub(super) fn staging_files(root: &FixtureRoot, parent: &Path, registered: bool) -> usize {
    let scratch = root.path().parent().unwrap().join("historical-staging");
    historical::staging(root.path(), &scratch);
    let mut count = 0;
    for entry in fs::read_dir(&scratch).unwrap() {
        let entry = entry.unwrap();
        let file = parent.join(entry.file_name());
        let bytes = fs::read(entry.path()).unwrap();
        if registered {
            let mut output = controls::WorkspaceOutputFile::create_new(&file)
                .unwrap()
                .unwrap();
            origin::record_created_workspace_output(&output).unwrap();
            output.write_all(&bytes).unwrap();
            let complete = output.finish().unwrap();
            origin::record_completed_workspace_output(&complete).unwrap();
            assert_eq!(complete.len(), bytes.len() as u64);
            assert_eq!(complete.digest(), <[u8; 32]>::from(Sha256::digest(&bytes)));
        } else {
            fs::write(file, bytes).unwrap();
        }
        count += 1;
    }
    count
}
