use super::*;
use crate::storage::{
    managed::GraphStorage,
    publish_fixture,
    syntax::{SyntaxSnapshot, Writer},
};
use std::{fs, path::PathBuf};

fn repository() -> PathBuf {
    let root = crate::test_paths::unique_temp_dir("retirement");
    fs::create_dir_all(root.join(".codebaseGraph/syntax-v6")).unwrap();
    root.canonicalize().unwrap()
}

fn publish(repo: &Path, direct: bool) {
    let root = repo.join(".codebaseGraph/syntax-v6");
    let owner = crate::storage::syntax::owner_receipt(
        path_identity(repo).unwrap(),
        path_identity(&root).unwrap(),
    )
    .unwrap();
    fs::write(root.join("syntax-owner"), owner).unwrap();
    Writer::acquire(&root)
        .unwrap()
        .publish_checked(vec![], direct, || Ok(()))
        .unwrap();
}

fn retire(repo: &Path, managed: Option<&Path>) -> bool {
    let state = repo.join(".codebaseGraph");
    retire_syntax_legacy(
        repo,
        managed,
        &state.join("repository_graph.ldb"),
        &state.join("manifest.json"),
    )
    .unwrap()
}

#[test]
fn managed_commit_requires_intact_receipts_and_retries_after_reader_release() {
    let repo = repository();
    let state = repo.join(".codebaseGraph");
    let storage = state.join("storage");
    let id = publish_fixture(&storage);
    let store = GraphStorage::managed(&storage);
    let paths = store.layout().generation(&id).unwrap();
    let held = store.open_read().unwrap();
    let mut writer = store.syntax_authority().unwrap();
    writer.release_recovery_guards();
    assert!(retire(&repo, Some(&storage)));
    publish(&repo, false);
    assert!(retire(&repo, Some(&storage)));
    assert!(paths.db_path().exists());
    drop(held);
    check_protected_generation(&repo, &storage, &store, &paths);
    check_successor_evidence(&repo, &storage, &store, &paths);
    check_managed_restart(&repo, &storage, &store, &paths);
}

fn check_managed_restart(
    repo: &Path,
    storage: &Path,
    store: &ManagedStore,
    paths: &GenerationPaths,
) {
    let state = repo.join(".codebaseGraph");
    for _ in 0..2 {
        assert!(!retire(repo, Some(storage)));
        assert!(!paths.db_path().exists());
        assert!(!paths.manifest_path().exists());
        assert!(store.resolve_active_read().unwrap().is_none());
        SyntaxSnapshot::open(&state.join("syntax-v6")).unwrap();
        publish(repo, false);
    }
}

#[test]
fn legacy_names_never_authorize_foreign_bytes() {
    for managed in [false, true] {
        let repo = repository();
        let state = repo.join(".codebaseGraph");
        let storage = state.join("storage");
        let (mut writer, db) = foreign_destination(&state, &storage, managed);
        writer.release_recovery_guards();
        fs::write(&db, b"unrecognized").unwrap();
        publish(&repo, !managed);
        for _ in 0..2 {
            assert!(retire(&repo, managed.then_some(storage.as_path())));
            assert_eq!(fs::read(&db).unwrap(), b"unrecognized");
        }
    }
}

#[test]
fn direct_association_held_reader_retry_rebuild_and_restart() {
    use crate::storage::maintenance::historical;
    let repo = historical::repository();
    let state = repo.join(".codebaseGraph");
    let db = state.join("repository_graph.ldb");
    let manifest = state.join("manifest.json");
    let (store, layout) = direct_fixture(&repo, &db, &manifest);
    let mut writer = store.syntax_authority().unwrap();
    writer.release_recovery_guards();
    super::super::retirement::mark_explicit_direct_rebuild_active(&layout, &writer).unwrap();
    check_direct_interruption(&repo, &state, &db, &manifest);
    drop(writer);
    for _ in 0..2 {
        let mut writer = store.syntax_authority().unwrap();
        writer.release_recovery_guards();
        publish(&repo, true);
        assert!(!retire(&repo, None));
        assert!(!db.exists() && !manifest.exists());
        SyntaxSnapshot::open(&state.join("syntax-v6")).unwrap();
    }
}

#[test]
fn old_reference_snapshot_cannot_authorize_new_cleanup() {
    let repo = repository();
    let path = repo.join(".codebaseGraph/storage");
    publish_fixture(&path);
    let store = GraphStorage::managed(&path);
    let domain = ReferenceDomain::managed(store.layout()).unwrap();
    let before = super::super::ownership::tests::observed(&domain);
    drop(ReferenceMutation::begin_in_domain(&domain).unwrap());
    assert!(begin(&domain, &before).is_err());
}

#[test]
fn managed_syntax_bootstrap_provisions_canonical_maintenance_leases() {
    let repo = repository();
    let storage = repo.join(".codebaseGraph/storage");
    let store = GraphStorage::managed(&storage);
    drop(store.syntax_authority().unwrap());
    let state = exclusive(&store.layout().state_lock_path()).unwrap();
    let worker = exclusive(&store.layout().worker_lock_path()).unwrap();
    drop(store.syntax_authority().unwrap());
    assert!(state.is_current().unwrap() && worker.is_current().unwrap());
}

use crate::storage::{layout::generation::GenerationPaths, managed::ManagedStore};
fn check_protected_generation(
    repo: &Path,
    storage: &Path,
    store: &ManagedStore,
    paths: &GenerationPaths,
) {
    use crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease;
    let artifact = ArtifactUseLease::try_existing_shared_read(&store.layout().artifacts_root())
        .unwrap()
        .unwrap();
    assert!(retire(repo, Some(storage)));
    assert!(paths.db_path().exists());
    drop(artifact);
    let stranger = paths.root().join("unknown.bin");
    fs::write(&stranger, b"retain").unwrap();
    assert!(retire(repo, Some(storage)));
    assert_eq!(fs::read(&stranger).unwrap(), b"retain");
    fs::remove_file(stranger).unwrap();
    let sibling = store.layout().generations_root().join("untracked");
    fs::write(&sibling, b"keep").unwrap();
    assert!(retire(repo, Some(storage)));
    assert_eq!(fs::read(&sibling).unwrap(), b"keep");
    assert!(paths.db_path().exists());
    fs::remove_file(sibling).unwrap();
}
fn check_successor_evidence(
    repo: &Path,
    storage: &Path,
    store: &ManagedStore,
    paths: &GenerationPaths,
) {
    let state = repo.join(".codebaseGraph");
    let domain = ReferenceDomain::managed(store.layout()).unwrap();
    let epoch = super::super::ownership::tests::observed(&domain);
    let owner = state.join("syntax-v6/syntax-owner");
    let original = fs::read(&owner).unwrap();
    fs::write(&owner, b"other repository").unwrap();
    assert!(retire(repo, Some(storage)));
    assert!(paths.db_path().exists());
    fs::write(&owner, original).unwrap();
    let journal = state.join("syntax-v6/publication");
    fs::write(&journal, "foreign").unwrap();
    assert!(retire(repo, Some(storage)));
    assert!(paths.db_path().exists());
    fs::remove_file(journal).unwrap();
    assert_eq!(super::super::ownership::tests::observed(&domain), epoch);
}

fn foreign_destination(state: &Path, storage: &Path, managed: bool) -> (LockedFile, PathBuf) {
    let pair = (
        state.join("repository_graph.ldb"),
        state.join("manifest.json"),
    );
    if managed {
        let id = publish_fixture(storage);
        let store = GraphStorage::managed(storage);
        let db = store.layout().generation(&id).unwrap().db_path();
        (store.syntax_authority().unwrap(), db)
    } else {
        let layout = DirectLayout::new(&pair.0, &pair.1);
        fs::write(
            &pair.1,
            br#"{"schema_version":5,"ontology":"code","parser_version":"old","files":{}}"#,
        )
        .unwrap();
        let store = crate::storage::direct::DirectStore::new(layout).unwrap();
        (store.syntax_authority().unwrap(), pair.0)
    }
}

fn check_direct_interruption(repo: &Path, state: &Path, db: &Path, manifest: &Path) {
    use super::super::ownership::DatabaseUseLease;
    let reader = DatabaseUseLease::acquire_shared(db).unwrap();
    fs::create_dir(state.join("syntax-v6")).unwrap();
    publish(repo, true);
    assert!(retire(repo, None));
    assert!(db.exists() && manifest.exists());
    drop(reader);
    let alternate = DirectLayout::new(state.join("another.ldb"), manifest);
    super::super::ownership::register_direct_pair(&alternate).unwrap();
    assert!(retire(repo, None));
    assert!(db.exists() && manifest.exists());
    fs::remove_file(alternate.registration_path()).unwrap();
    direct::INTERRUPT_AFTER_DATABASE.set(true);
    assert!(retire(repo, None));
    assert!(!db.exists() && manifest.exists());
    assert!(retirement_started(repo, db, manifest).unwrap());
}

fn direct_fixture(
    repo: &Path,
    db: &Path,
    manifest: &Path,
) -> (crate::storage::direct::DirectStore, DirectLayout) {
    use crate::storage::direct::DirectStore;
    use crate::storage::maintenance::{
        historical, lifecycle::ownership::initialize_fresh_direct_domain,
    };
    let layout = DirectLayout::new(db, manifest);
    assert!(initialize_fresh_direct_domain(&layout).unwrap());
    let store = DirectStore::new(layout.clone()).unwrap();
    let writer = store.begin_write_explicit_rebuild().unwrap();
    historical::install(repo, &layout.artifact_root_path(), db, manifest);
    drop(writer);

    (store, layout)
}
