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
    let expected = SyntaxSnapshot::open(&state.join("syntax-v6"))
        .map(|s| crate::hash::hex_lower(&s.generation()))
        .unwrap_or_default();
    let db = state.join("repository_graph.ldb");
    let manifest = state.join("manifest.json");
    let target = if let Some(root) = managed {
        super::super::generations::tests::configured_target(repo, root)
    } else {
        crate::storage::inventory::MaintenanceTarget {
            repository_root: repo.to_owned(),
            state_root: state,
            storage_root: None,
            config_path: None,
            direct_pair: Some(crate::storage::inventory::DirectPair {
                database: db.clone(),
                manifest: manifest.clone(),
            }),
        }
    };
    let memory = CleanupMemory::new(crate::storage::maintenance::MAINTENANCE_MEMORY_BYTES).unwrap();
    retire_syntax_legacy(&target, &memory, &db, &manifest, true, &expected).unwrap_or(true)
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
    let (repo, store, writer, _) = active_direct();
    let state = repo.join(".codebaseGraph");
    let db = state.join("repository_graph.ldb");
    let manifest = state.join("manifest.json");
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

fn managed_build(external: bool) -> (crate::api::MaterializeOptions, PathBuf) {
    managed_build_in(
        crate::test_paths::unique_temp_dir("managed-retirement"),
        external,
    )
}

#[test]
fn managed_fixture_uses_the_same_writer_address_as_migration() {
    let base = crate::test_paths::unique_temp_dir("managed-spelling");
    fs::create_dir_all(base.join("child")).unwrap();
    let (options, db) = managed_build_in(base.join("child/../repo"), false);
    let owner = crate::api::context::RepositoryIdentity::capture(&options.selector()).unwrap();
    assert_eq!(options.storage_root, owner.storage_root);
    let (_, response) = crate::api::execute_materialization(&options).unwrap();
    assert!(!db.exists(), "{response:?}");
    fs::remove_dir_all(base).unwrap();
}

fn managed_build_in(repo: PathBuf, external: bool) -> (crate::api::MaterializeOptions, PathBuf) {
    fs::create_dir_all(&repo).unwrap();
    let repo = repo.canonicalize().unwrap();
    let state = repo.join(".codebaseGraph");
    fs::create_dir_all(&state).unwrap();
    fs::write(repo.join("a.rs"), "fn first() {}").unwrap();
    let storage = state.join("storage");
    let config = if external {
        repo.join("other.json")
    } else {
        state.join("config.json")
    };
    fs::write(
        &config,
        serde_json::to_vec(&serde_json::json!({"schema_version":3, "storage_root":storage}))
            .unwrap(),
    )
    .unwrap();
    let db = managed_database(&storage);
    (
        crate::api::MaterializeOptions {
            source_root: Some(repo),
            config: Some(config),
            storage_root: Some(storage),
            mode: "incremental".into(),
            ..Default::default()
        },
        db,
    )
}

#[test]
fn managed_build_refuses_unbound_external_config_retirement() {
    let (options, db) = managed_build(true);
    let (_, response) = crate::api::execute_materialization(&options).unwrap();
    assert!(db.exists(), "unbound external destination was deleted");
    assert!(response.cleanup_pending);
}

#[test]
fn managed_build_only_verified_prior_counts_as_control() {
    let (options, db) = managed_build(false);
    // The historical producer leaves a real terminal run. Finish its independent
    // bounded grants before testing steady-state receipt observations.
    finish_historical_run(&options, &db);
    for _ in 0..80 {
        let (_, response) = crate::api::execute_materialization(&options).unwrap();
        assert!(!db.exists(), "{response:?}");
        assert!(!response.cleanup_pending, "{response:?}");
    }
    fs::write(&db, "unknown").unwrap();
    let (_, response) = crate::api::execute_materialization(&options).unwrap();
    assert!(response.cleanup_pending);
    assert_eq!(fs::read(&db).unwrap(), b"unknown");
}

#[test]
fn managed_build_retires_after_supervisor_releases_domain() {
    let (options, db, owner) = supervised_build();
    let store = GraphStorage::managed(options.storage_root.as_ref().unwrap());
    let domain = ReferenceDomain::managed(store.layout()).unwrap();
    let before = crate::api::observe_before_dispatch(&owner);
    let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
    let (_, mut response) = crate::api::execute_materialization(&options).unwrap();
    assert!(db.exists());
    drop(mutation);
    crate::api::complete_supervised(&owner, before, &mut response);
    assert!(!db.exists(), "{response:?}");
}

#[test]
fn managed_build_rejects_changed_successor_and_late_direct_data() {
    for late_direct in [false, true] {
        let (options, db, owner) = supervised_build();
        let before = crate::api::observe_before_dispatch(&owner);
        let (_, mut response) = crate::api::execute_materialization(&options).unwrap();
        let (direct, manifest) = owner.direct_pair();
        if late_direct {
            fs::write(&direct, b"late publication").unwrap();
            fs::write(
                &manifest,
                br#"{"schema_version":5,"ontology":"code","parser_version":"fixture","files":{}}"#,
            )
            .unwrap();
        } else {
            fs::write(owner.repo_root.join("a.rs"), "fn changed() {}").unwrap();
            let (_, newer) = crate::api::execute_materialization(&options).unwrap();
            assert_ne!(response.active_generation, newer.active_generation);
        }
        crate::api::complete_supervised(&owner, before, &mut response);
        assert!(db.exists());
        assert!(response.cleanup_pending);
        if late_direct {
            assert_eq!(fs::read(direct).unwrap(), b"late publication");
        }
    }
}

fn managed_database(storage: &Path) -> PathBuf {
    let id = publish_fixture(storage);
    GraphStorage::managed(storage)
        .layout()
        .generation(&id)
        .unwrap()
        .db_path()
        .to_owned()
}
fn supervised_build() -> (
    crate::api::MaterializeOptions,
    PathBuf,
    crate::api::context::RepositoryIdentity,
) {
    let (mut options, db) = managed_build(false);
    options.supervised = true;
    let owner = crate::api::context::RepositoryIdentity::capture(&options.selector()).unwrap();
    (options, db, owner)
}

fn finish_historical_run(options: &crate::api::MaterializeOptions, db: &Path) {
    for _ in 0..64 {
        let (_, response) = crate::api::execute_materialization(options).unwrap();
        assert!(!db.exists());
        if !response.cleanup_pending {
            return;
        }
    }
    panic!("managed retirement failed to converge");
}
#[test]
fn direct_build_retires_after_supervisor_releases_domain() {
    let (repo, _, writer, layout) = active_direct();
    let db = layout.db_path().to_owned();
    let manifest = layout.manifest_path().to_owned();
    drop(writer);
    let options = crate::api::MaterializeOptions {
        source_root: Some(repo),
        db: Some(db.clone()),
        manifest: Some(manifest.clone()),
        mode: "incremental".into(),
        supervised: true,
        ..Default::default()
    };
    let domain = ReferenceDomain::direct(&layout).unwrap();
    let owner = crate::api::context::RepositoryIdentity::capture(&options.selector()).unwrap();
    for _ in 0..2 {
        let before = crate::api::observe_before_dispatch(&owner);
        let mutation = ReferenceMutation::begin_in_domain(&domain).unwrap();
        let (_, mut response) = crate::api::execute_materialization(&options).unwrap();
        drop(mutation);
        crate::api::complete_supervised(&owner, before, &mut response);
        assert!(!db.exists() && !manifest.exists(), "{response:?}");
    }
}

#[test]
fn managed_build_defers_nonregular_prior_without_inspecting_contents() {
    let (options, db) = managed_build(false);
    let root = options.storage_root.as_ref().unwrap();
    let prior = root.join(crate::storage::maintenance::MANAGED_PRIOR);
    fs::create_dir(&prior).unwrap();
    let sentinel = prior.join("caller");
    fs::write(&sentinel, "preserve").unwrap();
    check_unverified_prior(&options, &db, &prior);
    #[cfg(unix)]
    {
        let foreign = root.join("unrelated");
        fs::rename(&prior, &foreign).unwrap();
        std::os::unix::fs::symlink(&foreign, &prior).unwrap();
        check_unverified_prior(&options, &db, &prior);
        assert_eq!(fs::read_link(&prior).unwrap(), foreign);
        assert_eq!(fs::read(foreign.join("caller")).unwrap(), b"preserve");
    }
}
fn check_unverified_prior(options: &crate::api::MaterializeOptions, db: &Path, prior: &Path) {
    for supervised in [false, true, false, true] {
        let mut options = options.clone();
        options.supervised = supervised;
        let owner = crate::api::context::RepositoryIdentity::capture(&options.selector()).unwrap();
        let before = crate::api::observe_before_dispatch(&owner);
        let (_, mut response) = crate::api::execute_materialization(&options).unwrap();
        if supervised {
            crate::api::complete_supervised(&owner, before, &mut response);
        }
        assert!(response
            .diagnostics
            .iter()
            .any(|msg| msg.contains("unverified managed prior")));
        assert!(response.cleanup_pending && db.exists());
        assert_eq!(fs::read(prior.join("caller")).unwrap(), b"preserve");
    }
}

fn active_direct() -> (
    PathBuf,
    crate::storage::direct::DirectStore,
    crate::storage::locks::WriterLease,
    DirectLayout,
) {
    use crate::storage::maintenance::historical;
    let repo = historical::repository();
    let state = repo.join(".codebaseGraph");
    let db = state.join("repository_graph.ldb");
    let manifest = state.join("manifest.json");
    let (store, layout) = direct_fixture(&repo, &db, &manifest);
    let mut writer = store.syntax_authority().unwrap();
    writer.release_recovery_guards();
    super::super::retirement::mark_explicit_direct_rebuild_active(&layout, &writer).unwrap();
    (repo, store, writer, layout)
}

#[test]
fn direct_companions_preserved_and_only_validated_partitions_retire() {
    use crate::storage::layout::sidecars::direct_bundle_paths;
    let (repo, _store, _writer, layout) = active_direct();
    let paths = direct_bundle_paths(layout.db_path());
    let cache = layout.artifact_root_path();
    let leaves = partition_files(&cache);
    assert!(!leaves.is_empty());
    let other = leaves[0].with_file_name("foreign");
    fs::write(&other, "unrelated").unwrap();
    fs::create_dir(repo.join(".codebaseGraph/syntax-v6")).unwrap();
    publish(&repo, true);
    prepare_companions(&repo, &paths);
    assert!(!retire(&repo, None));
    assert!(!layout.db_path().exists() && !layout.manifest_path().exists());
    assert!(leaves.iter().all(|p| !p.exists()));
    assert_eq!(fs::read(other).unwrap(), b"unrelated");
    for path in &paths[4..] {
        assert_eq!(fs::read(path).unwrap(), b"search");
    }
    assert!(!retire(&repo, None));
}

fn prepare_companions(repo: &Path, paths: &[PathBuf]) {
    for path in &paths[4..9] {
        fs::write(path, "search").unwrap();
    }
    assert!(retire(repo, None));
    assert!(paths[0].exists());
    fs::write(&paths[9], "search").unwrap();
    reject_unproven_companions(repo, paths);
}

fn reject_unproven_companions(repo: &Path, paths: &[PathBuf]) {
    fs::write(&paths[1], "journal").unwrap();
    assert!(retire(repo, None));
    assert_eq!(fs::read(&paths[1]).unwrap(), b"journal");
    fs::remove_file(&paths[1]).unwrap();
    let alias = repo.join("alias");
    fs::hard_link(&paths[4], &alias).unwrap();
    assert!(retire(repo, None));
    assert!(paths[0].exists());
    fs::remove_file(alias).unwrap();
    let reader = super::super::ownership::DatabaseUseLease::acquire_shared(&paths[0]).unwrap();
    assert!(retire(repo, None));
    assert!(paths[0].exists());
    drop(reader);
}

fn partition_files(cache: &Path) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    for entry in fs::read_dir(cache).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            paths.extend(partition_files(&path));
        } else if entry.file_name() == "partition.json" {
            paths.push(path);
        }
    }
    paths
}

#[test]
fn direct_companions_changed_cache_is_retained_after_durable_retirement() {
    use crate::storage::maintenance::lifecycle::ownership::ArtifactUseLease;
    let (repo, _store, _writer, layout) = active_direct();
    let cache = layout.artifact_root_path();
    let leaf = partition_files(&cache).pop().unwrap();
    fs::create_dir(repo.join(".codebaseGraph/syntax-v6")).unwrap();
    publish(&repo, true);
    let reader = ArtifactUseLease::try_existing_shared_read(&cache)
        .unwrap()
        .unwrap();
    assert!(retire(&repo, None));
    assert!(leaf.exists() && layout.db_path().exists());
    drop(reader);
    direct::REPLACE_AFTER_PAIR.set(Some(leaf.clone()));
    assert!(retire(&repo, None));
    assert!(!layout.db_path().exists() && !layout.manifest_path().exists());
    assert_eq!(fs::read(&leaf).unwrap(), b"changed after retirement");
    assert!(!retire(&repo, None));
    assert_eq!(fs::read(&leaf).unwrap(), b"changed after retirement");
}
