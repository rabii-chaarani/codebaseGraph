use super::detailed::*;
#[cfg(windows)]
use super::paths::real_path_with_metadata;
use super::roles::repository_name;
use super::*;
use fs2::FileExt;
use std::collections::BTreeMap;
#[cfg(unix)]
use std::collections::BTreeSet;
use std::fs::{self, File};
#[cfg(windows)]
use std::path::Component;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
static SEQUENCE: AtomicU64 = AtomicU64::new(0);
struct Fixture {
    root: PathBuf,
    target: MaintenanceTarget,
}
impl Fixture {
    fn new() -> Self {
        let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
            "inventory-fixture-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        let target = MaintenanceTarget {
            repository_root: root.clone(),
            state_root: root.join(".codebaseGraph"),
            storage_root: None,
            direct_pair: None,
            config_path: None,
        };
        Self { root, target }
    }
    fn put(&self, path: &str, bytes: &[u8]) {
        let path = self.target.state_root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }
    fn active(&self) {
        self.put("config.json", br#"{"schema_version":3}"#);
        self.put("storage/writer.lock", b"");
        self.put("storage/state.lock", b"");
        self.put(
            "storage/active.json",
            br#"{"schema_version":2,"generation_id":"current"}"#,
        );
        self.put("storage/generations/gen-current/graph.ldb", b"graph");
        self.put(
            "storage/generations/gen-current/manifest.json",
            format!(
                r#"{{"files":{{"a":{{"artifact_key":"{}"}}}}}}"#,
                "a".repeat(64)
            )
            .as_bytes(),
        );
        self.put(
            &format!("storage/artifacts/aa/{}/partition.json", "a".repeat(64)),
            b"cached",
        );
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.root).unwrap();
    }
}
fn tree(root: &Path) -> BTreeMap<PathBuf, (Stamp, Option<Vec<u8>>)> {
    fn walk(path: &Path, out: &mut BTreeMap<PathBuf, (Stamp, Option<Vec<u8>>)>) {
        let m = fs::symlink_metadata(path).unwrap();
        out.insert(
            path.to_owned(),
            (
                stamp(&m),
                if m.is_file() {
                    Some(fs::read(path).unwrap())
                } else {
                    None
                },
            ),
        );
        if m.is_dir() {
            for entry in fs::read_dir(path).unwrap() {
                walk(&entry.unwrap().path(), out);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, &mut out);
    out
}
#[test]
fn bounded_detailed_inventory_retains_overdeep_state_and_reports_unknown_totals() {
    let fixture = Fixture::new();
    fixture.active();
    let mut path = fixture.target.state_root.join("native-staging");
    for _ in 0..70 {
        path.push("d");
    }
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("untouched.csv"), b"foreign bytes").unwrap();
    let before = tree(&fixture.root);
    let observation = inspect_storage(&fixture.target);
    assert_eq!(observation.status, InventoryStatus::Partial);
    assert!(observation
        .issues
        .iter()
        .any(|reason| reason == "inventory_resource_limit_retained"));
    assert_eq!(observation.totals.logical_bytes, None);
    assert_eq!(observation.totals.allocated_bytes, None);
    assert_eq!(tree(&fixture.root), before);
}

#[cfg(windows)]
#[test]
fn dc_s1_windows_canonical_prefix_is_probed_only_as_complete_root() {
    let fixture = Fixture::new();
    let canonical = fs::canonicalize(&fixture.root).unwrap();
    assert!(
        matches!(canonical.components().next(), Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::VerbatimDisk(_) | std::path::Prefix::VerbatimUNC(_, _)))
    );
    assert!(real_path(&canonical));
    assert!(real_path(canonical.ancestors().last().unwrap()));
    assert!(!real_path(&canonical.join("missing-component")));
    assert!(!real_path(Path::new(r"\\.\C:\")));
    // Ordinary default storage observation must reach its real state,
    // rather than fail centrally before any candidate-specific checks.
    let inventory = inspect_storage(&fixture.target);
    assert_eq!(inventory.status, InventoryStatus::Missing);
    assert!(!inventory
        .issues
        .iter()
        .any(|issue| issue == "invalid_repository_or_state_identity"));
}

#[cfg(windows)]
#[test]
fn dc_s1_windows_prefix_only_malformed_roots_are_rejected_without_io() {
    for input in [
        r"\\?\C:",
        r"\\?\UNC\",
        r"\\?\UNC\server",
        r"\\?\UNC\\share",
        r"\\?\GLOBALROOT",
        r"\\.\C:",
    ] {
        assert!(
            !real_path_with_metadata(Path::new(input), |_| {
                panic!("malformed or unsupported root must not be probed: {input}")
            }),
            "{input}"
        );
    }
}

#[cfg(windows)]
#[test]
fn dc_s1_windows_prefix_only_unavailable_unc_root_is_rejected() {
    let root = Path::new(r"\\?\UNC\localhost\codebasegraph-unavailable-share");
    assert_eq!(root.components().count(), 1);
    let mut calls = 0;
    assert!(!real_path_with_metadata(root, |observed| {
        assert_eq!(observed.as_os_str(), root.as_os_str());
        calls += 1;
        Err(std::io::Error::from(std::io::ErrorKind::NotFound))
    }));
    assert_eq!(calls, 1);
}

#[cfg(windows)]
#[test]
fn dc_s1_windows_prefix_only_available_unc_root_requires_directory_metadata() {
    let fixture = Fixture::new();
    let directory = fs::symlink_metadata(&fixture.root).unwrap();
    let file = fixture.root.join("file");
    fs::write(&file, b"not a directory").unwrap();
    let file_metadata = fs::symlink_metadata(file).unwrap();
    // Supply deterministic existing metadata: Windows CI need not expose
    // an administrative/network share to exercise its native path parser.
    let root = Path::new(r"\\?\UNC\server\share");
    assert_eq!(root.components().count(), 1);
    let mut calls = 0;
    assert!(real_path_with_metadata(root, |observed| {
        assert_eq!(observed.as_os_str(), root.as_os_str());
        calls += 1;
        Ok(directory.clone())
    }));
    assert_eq!(calls, 1);
    assert!(!real_path_with_metadata(
        root,
        |_| Ok(file_metadata.clone())
    ));
    assert!(!real_path_with_metadata(root, |_| {
        Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
    }));
}

#[cfg(windows)]
#[test]
fn dc_s1_windows_root_prefix_fix_keeps_symlink_ancestor_rejection() {
    let fixture = Fixture::new();
    let foreign = Fixture::new();
    fs::create_dir(foreign.root.join("nested")).unwrap();
    let alias = fixture.root.join("foreign-alias");
    std::os::windows::fs::symlink_dir(&foreign.root, &alias).unwrap();
    assert!(!real_path(&alias));
    assert!(!real_path(&alias.join("nested")));
    assert!(!real_path(&alias.join("nested/../nested")));
    assert!(!real_path(Path::new(
        r"\\?\GLOBALROOT\Device\HarddiskVolume1\"
    )));
    fs::remove_dir(alias).unwrap();
}

#[test]
fn dc_s1_a1_classifies_and_counts_active_live_recovery_and_legacy() {
    let fixture = Fixture::new();
    fixture.active();
    for (path, bytes) in [
        (
            "storage/runs/run-live/journal.json",
            b"publishing".as_slice(),
        ),
        ("storage/runs/run-orphan/staging/source", b"orphan"),
        ("storage/generations/gen-old/graph.ldb", b"old"),
        ("storage/phases/unknown/proof.json", b"proof"),
        ("native-staging/run-old/import.csv", b"legacy"),
        (
            "storage/artifacts/aa/.replaced-key-nonce/partition.json",
            b"backup",
        ),
        ("storage/artifacts/.tmp-key-nonce/partition.json", b"temp"),
    ] {
        fixture.put(path, bytes);
    }
    let before = tree(&fixture.root);
    let inventory = inspect_storage(&fixture.target);
    for (suffix, category, disposition) in [
        (
            "gen-current/graph.ldb",
            InventoryCategory::ActiveGraph,
            Disposition::Retain,
        ),
        (
            "run-live/journal.json",
            InventoryCategory::LiveRun,
            Disposition::Deferred,
        ),
        (
            "run-orphan/staging/source",
            InventoryCategory::LiveRun,
            Disposition::Deferred,
        ),
        (
            "gen-old/graph.ldb",
            InventoryCategory::LeasedGeneration,
            Disposition::Deferred,
        ),
        (
            "run-old/import.csv",
            InventoryCategory::LegacyStaging,
            Disposition::Deferred,
        ),
        (
            ".replaced-key-nonce/partition.json",
            InventoryCategory::ArtifactTemporary,
            Disposition::Deferred,
        ),
        (
            "unknown/proof.json",
            InventoryCategory::RecoveryEvidence,
            Disposition::Retain,
        ),
    ] {
        let entry = inventory
            .entries
            .iter()
            .find(|e| e.path.ends_with(suffix))
            .unwrap();
        assert_eq!((entry.category, entry.disposition), (category, disposition));
    }
    assert!(inventory
        .entries
        .iter()
        .any(|e| e.category == InventoryCategory::ActiveCache
            && e.disposition == Disposition::Retain));
    let expected: u64 = before
        .values()
        .filter_map(|(_, bytes)| bytes.as_ref().map(|b| b.len() as u64))
        .sum();
    assert_eq!(inventory.totals.logical_bytes, Some(expected));
    assert_eq!(
        inventory.totals.files,
        before.values().filter(|(_, b)| b.is_some()).count() as u64
    );
    assert_eq!(before, tree(&fixture.root));
}
#[test]
fn dc_s1_a2_missing_and_dropped_observations_do_not_create_or_repair() {
    let fixture = Fixture::new();
    let before = tree(&fixture.root);
    assert_eq!(
        inspect_storage(&fixture.target).status,
        InventoryStatus::Missing
    );
    assert_eq!(before, tree(&fixture.root));
    fixture.active();
    fixture.put("storage/runs/run-abandoned/journal.json", b"corrupt");
    fixture.put("storage/.publish.journal.json", b"recoverable");
    let before = tree(&fixture.root);
    drop(inspect_storage(&fixture.target));
    assert_eq!(before, tree(&fixture.root));
    let caught = std::panic::catch_unwind(|| {
        inspect_with_hook(&fixture.target, || panic!("interrupted observation"))
    });
    assert!(caught.is_err());
    assert_eq!(before, tree(&fixture.root));
    let file = File::open(fixture.target.state_root.join("storage/writer.lock")).unwrap();
    FileExt::try_lock_exclusive(&file).unwrap();
}
#[test]
fn dc_s1_a3_constant_pointer_does_not_hide_artifact_and_run_mutations() {
    let fixture = Fixture::new();
    fixture.active();
    fixture.put("storage/runs/run-live/staging/source", b"before");
    let inventory = inspect_with_hook(&fixture.target, || {
        fixture.put("storage/runs/run-live/staging/source", b"after-longer");
        fixture.put("storage/artifacts/.tmp-new/partition.json", b"new");
    });
    assert_eq!(inventory.active_generation.as_deref(), Some("current"));
    assert_eq!(inventory.status, InventoryStatus::Partial);
    assert!(inventory
        .issues
        .iter()
        .any(|s| s == "storage_changed_during_observation"));
    assert!(!inventory.totals.observation_complete);
}
#[test]
fn dc_s1_a3_invalid_pointer_and_foreign_direct_are_retained() {
    let fixture = Fixture::new();
    fixture.active();
    fixture.put(
        "storage/active.json",
        br#"{"schema_version":2,"generation_id":"../escape"}"#,
    );
    let mut target = fixture.target.clone();
    target.direct_pair = Some(DirectPair {
        database: fixture.root.join("custom.ldb"),
        manifest: fixture.root.join("custom.json"),
    });
    let before = tree(&fixture.root);
    let inventory = inspect_storage(&target);
    assert_eq!(inventory.active_generation, None);
    assert_eq!(inventory.status, InventoryStatus::Invalid);
    assert!(inventory
        .issues
        .iter()
        .any(|s| s == "direct_destination_repository_binding_required"));
    assert!(inventory
        .entries
        .iter()
        .all(|e| e.disposition != Disposition::PotentialReclamation));
    assert_eq!(before, tree(&fixture.root));
}
#[cfg(unix)]
#[test]
fn dc_s1_a3_symlinks_are_not_followed_and_sizes_are_unknown() {
    use std::os::unix::fs::symlink;
    let fixture = Fixture::new();
    fixture.active();
    fs::create_dir(fixture.root.join("outside")).unwrap();
    fs::write(fixture.root.join("outside/sentinel"), b"outside").unwrap();
    symlink(
        fixture.root.join("outside"),
        fixture.target.state_root.join("foreign"),
    )
    .unwrap();
    let before = tree(&fixture.root);
    let inventory = inspect_storage(&fixture.target);
    let link = inventory
        .entries
        .iter()
        .find(|e| e.path.ends_with("foreign"))
        .unwrap();
    assert_eq!(link.logical_bytes, None);
    assert!(!inventory
        .entries
        .iter()
        .any(|e| e.path.ends_with("foreign/sentinel")));
    assert_eq!(inventory.totals.logical_bytes, None);
    assert_eq!(before, tree(&fixture.root));
}
#[test]
fn dc_s1_a4_repeat_observation_is_deterministic() {
    let fixture = Fixture::new();
    fixture.active();
    let a = inspect_storage(&fixture.target);
    let b = inspect_storage(&fixture.target);
    assert_eq!(a.entries, b.entries);
    assert_eq!(a.totals, b.totals);
    assert_eq!(a.issues, b.issues);
    assert_eq!(serde_json::to_value(a.status).unwrap(), "partial");
}
#[cfg(unix)]
#[test]
fn physical_hardlinks_count_once_and_allocation_uses_filesystem_blocks() {
    use std::os::unix::fs::MetadataExt;
    let fixture = Fixture::new();
    fixture.active();
    fixture.put("first", b"hardlink-content");
    fs::hard_link(
        fixture.target.state_root.join("first"),
        fixture.target.state_root.join("second"),
    )
    .unwrap();
    let inventory = inspect_storage(&fixture.target);
    assert_eq!(inventory.totals.duplicate_files, 1);
    let second = inventory
        .entries
        .iter()
        .find(|e| e.path.ends_with("second"))
        .unwrap();
    assert_eq!(
        (second.files, second.logical_bytes, second.allocated_bytes),
        (0, Some(0), Some(0))
    );
    let mut seen = BTreeSet::new();
    let expected: u64 = tree(&fixture.target.state_root)
        .keys()
        .filter_map(|p| {
            let m = fs::symlink_metadata(p).unwrap();
            if seen.insert((m.dev(), m.ino())) {
                Some(m.blocks() * 512)
            } else {
                None
            }
        })
        .sum();
    assert_eq!(inventory.totals.allocated_bytes, Some(expected));
}
#[test]
fn busy_writer_is_reported_without_waiting_or_mutation() {
    let fixture = Fixture::new();
    fixture.active();
    let before = tree(&fixture.root);
    let lock = File::open(fixture.target.state_root.join("storage/writer.lock")).unwrap();
    FileExt::try_lock_exclusive(&lock).unwrap();
    let inventory = inspect_storage(&fixture.target);
    drop(lock);
    assert_eq!(inventory.status, InventoryStatus::Busy);
    assert_eq!(before, tree(&fixture.root));
}
#[test]
fn recognized_direct_pair_uses_repository_identity() {
    let fixture = Fixture::new();
    fixture.active();
    fixture.put(
        &format!("{}_graph.ldb", repository_name(&fixture.root)),
        b"direct",
    );
    fixture.put("manifest.json", b"{}");
    let inventory = inspect_storage(&fixture.target);
    assert!(inventory
        .entries
        .iter()
        .any(|e| e.category == InventoryCategory::RetiredDirect
            && e.path.extension().is_some_and(|e| e == "ldb")));
}
#[test]
fn configured_ancestor_root_is_rejected_without_scanning_sources() {
    let fixture = Fixture::new();
    fixture.active();
    let mut target = fixture.target.clone();
    target.storage_root = Some(fixture.root.clone());
    let inventory = inspect_storage(&target);
    assert_eq!(inventory.status, InventoryStatus::Invalid);
    assert!(inventory.entries.is_empty());
}
#[test]
fn existing_live_lease_is_observed_without_recovery() {
    let fixture = Fixture::new();
    fixture.active();
    fixture.put("storage/runs/run-live/lease.lock", b"");
    let file = File::open(
        fixture
            .target
            .state_root
            .join("storage/runs/run-live/lease.lock"),
    )
    .unwrap();
    FileExt::try_lock_exclusive(&file).unwrap();
    let inventory = inspect_storage(&fixture.target);
    assert!(inventory
        .entries
        .iter()
        .any(|e| e.category == InventoryCategory::LiveRun
            && e.reason == "existing_lease_in_use_retained"
            && e.disposition == Disposition::Retain));
}
#[cfg(unix)]
#[test]
fn hardlinked_direct_identity_is_unknown() {
    let fixture = Fixture::new();
    fixture.active();
    let name = format!("{}_graph.ldb", repository_name(&fixture.root));
    fixture.put(&name, b"direct");
    fs::hard_link(
        fixture.target.state_root.join(&name),
        fixture.target.state_root.join("manifest.json"),
    )
    .unwrap();
    let inventory = inspect_storage(&fixture.target);
    assert!(inventory
        .issues
        .iter()
        .any(|i| i == "ambiguous_direct_physical_identity_retained"));
    assert!(!inventory
        .entries
        .iter()
        .any(|e| e.category == InventoryCategory::RetiredDirect));
}
fn write_config(path: &Path, storage: &Path, repository: &Path) {
    fs::write(
        path,
        serde_json::to_vec(
            &serde_json::json!({"schema_version":3,"repo_root":repository,"storage_root":storage}),
        )
        .unwrap(),
    )
    .unwrap();
}
#[test]
fn review_scope_rejects_source_state_and_unregistered_external_storage() {
    let fixture = Fixture::new();
    fixture.active();
    fs::create_dir(fixture.root.join("knowledge")).unwrap();
    fs::write(fixture.root.join("knowledge/source.md"), b"curated source").unwrap();
    let foreign = Fixture::new();
    foreign.put("storage/foreign/sentinel", b"foreign");
    let mut target = fixture.target.clone();
    target.state_root = fixture.root.join("knowledge");
    let before = tree(&fixture.root);
    let outside_before = tree(&foreign.root);
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
    target = fixture.target.clone();
    target.storage_root = Some(foreign.target.state_root.join("storage"));
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
    assert_eq!(before, tree(&fixture.root));
    assert_eq!(outside_before, tree(&foreign.root));
}
#[test]
fn review_bound_external_store_survives_missing_conventional_state() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    external.active();
    let storage = external.target.state_root.join("storage");
    let config = fixture.root.join("external-config.json");
    write_config(&config, &storage, &fixture.root);
    let mut target = fixture.target.clone();
    target.config_path = Some(config);
    target.storage_root = Some(storage.clone());
    let before = tree(&fixture.root);
    let external_before = tree(&external.root);
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Partial);
    assert_eq!(observation.active_generation.as_deref(), Some("current"));
    assert!(observation.entries.iter().any(|e| e.path
        == storage.join("generations/gen-current/graph.ldb")
        && e.category == InventoryCategory::ActiveGraph));
    assert!(!target.state_root.exists());
    assert_eq!(before, tree(&fixture.root));
    assert_eq!(external_before, tree(&external.root));
}
#[test]
fn review_external_config_requires_matching_repository_binding() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    external.active();
    let storage = external.target.state_root.join("storage");
    let config = fixture.root.join("external-config.json");
    write_config(&config, &storage, &external.root);
    let mut target = fixture.target.clone();
    target.config_path = Some(config);
    target.storage_root = Some(storage);
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
}
fn direct_fixture(fixture: &Fixture) -> DirectPair {
    let pair = default_direct(&fixture.target);
    fixture.put(
        pair.database.file_name().unwrap().to_str().unwrap(),
        b"selected direct",
    );
    fixture.put(
        "manifest.json",
        serde_json::to_string(
            &serde_json::json!({"schema_version":2,"files":{"a":{"artifact_key":"b".repeat(64)}}}),
        )
        .unwrap()
        .as_bytes(),
    );
    let artifact = direct_geometry::artifact_root(&pair)
        .join("bb")
        .join("b".repeat(64))
        .join("partition.json");
    fs::create_dir_all(artifact.parent().unwrap()).unwrap();
    fs::write(artifact, b"current cache").unwrap();
    pair
}

#[test]
fn measurement_manifest_witness_controls_active_cache_classification() {
    let fixture = Fixture::new();
    let pair = direct_fixture(&fixture);
    let mut target = fixture.target.clone();
    target.direct_pair = Some(pair.clone());
    let memory =
        crate::storage::maintenance::collection::budget::CleanupMemory::new(2 * 1024 * 1024)
            .unwrap();
    let key = "b".repeat(64);
    let escaped = format!(r"\u0062{}", "b".repeat(63));
    let manifests = [
        (
            format!(r#"{{"schema_version":5,"files":{{"a":{{"artifact_key":"{key}"}}}}}}"#),
            true,
        ),
        (
            format!(r#"{{"schema_version":4,"files":{{"a":{{"artifact_key":"{key}"}}}}}}"#),
            false,
        ),
        (
            format!(
                r#"{{"schema_version":5,"files":{{"a":{{"artifact_key":"{key}","artifact_key":null}}}}}}"#
            ),
            false,
        ),
        (
            format!(r#"{{"schema_version":5,"files":{{"a":{{"artifact_key":"{escaped}"}}}}}}"#),
            false,
        ),
    ];
    for (manifest, verified) in manifests {
        fs::write(&pair.manifest, manifest).unwrap();
        let observation = measurement::observe(&target, &memory, &|| false).unwrap();
        assert_eq!(observation.references_complete, verified);
        assert_eq!(observation.categories[1].logical.is_some(), verified);
    }
}

fn assert_current_direct(observation: &StorageInventory, pair: &DirectPair) {
    assert!(observation.entries.iter().any(|e| e.path == pair.database
        && e.category == InventoryCategory::ActiveGraph
        && e.disposition == Disposition::Retain));
    assert!(observation
        .entries
        .iter()
        .any(|e| e.path.ends_with("partition.json")
            && e.category == InventoryCategory::ActiveCache
            && e.disposition == Disposition::Retain));
    assert!(!observation
        .entries
        .iter()
        .any(|e| e.path == pair.database && e.category == InventoryCategory::RetiredDirect));
}
#[test]
fn review_default_direct_only_is_current_graph_and_cache() {
    let fixture = Fixture::new();
    let pair = direct_fixture(&fixture);
    let before = tree(&fixture.root);
    let observation = inspect_storage(&fixture.target);
    assert_current_direct(&observation, &pair);
    assert_eq!(before, tree(&fixture.root));
}
#[test]
fn review_explicit_direct_alongside_managed_is_current() {
    let fixture = Fixture::new();
    fixture.active();
    let pair = direct_fixture(&fixture);
    let mut target = fixture.target.clone();
    target.direct_pair = Some(pair.clone());
    assert_current_direct(&inspect_storage(&target), &pair);
}
#[test]
fn review_managed_config_makes_unselected_default_direct_former() {
    let fixture = Fixture::new();
    fixture.active();
    let pair = direct_fixture(&fixture);
    let observation = inspect_storage(&fixture.target);
    assert!(observation.entries.iter().any(|e| e.path == pair.database
        && e.category == InventoryCategory::RetiredDirect
        && e.disposition == Disposition::Deferred));
    assert!(observation
        .entries
        .iter()
        .any(|e| e.path.ends_with("gen-current/graph.ldb")
            && e.category == InventoryCategory::ActiveGraph));
}
#[test]
fn review_case_alias_roots_are_rejected_without_double_counting() {
    let fixture = Fixture::new();
    fixture.active();
    let alias = fixture.root.join(".CODEBASEGRAPH");
    if !alias.exists() {
        eprintln!("case-alias scenario unavailable on this case-sensitive fixture filesystem");
        return;
    }
    assert!(same_physical_path(&alias, &fixture.target.state_root));
    let baseline = inspect_storage(&fixture.target);
    let mut target = fixture.target.clone();
    target.storage_root = Some(alias);
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
    assert!(observation.totals.directories <= baseline.totals.directories);
}
#[test]
fn review_current_configuration_is_revalidated_on_every_observation() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    external.active();
    let storage = external.target.state_root.join("storage");
    let config = fixture.root.join("external-config.json");
    write_config(&config, &storage, &fixture.root);
    let mut target = fixture.target.clone();
    target.config_path = Some(config.clone());
    target.storage_root = Some(storage.clone());
    let observation =
        inspect_with_hook(&target, || write_config(&config, &storage, &external.root));
    assert!(observation
        .issues
        .iter()
        .any(|i| i == "storage_changed_during_observation"));
    let second = inspect_storage(&target);
    assert_eq!(second.status, InventoryStatus::Invalid);
    assert!(second.entries.is_empty());
}
#[test]
fn review_external_current_direct_config_observes_exact_bundle_without_local_state() {
    let fixture = Fixture::new();
    let external = Fixture::new();
    let pair = direct_fixture(&external);
    let config = fixture.root.join("direct-config.json");
    fs::write(&config,serde_json::to_vec(&serde_json::json!({"repo_root":fixture.root,"database_path":pair.database,"manifest_path":pair.manifest})).unwrap()).unwrap();
    fs::write(external.root.join("foreign-sentinel"), b"foreign source").unwrap();
    let mut target = fixture.target.clone();
    target.config_path = Some(config);
    let before = tree(&external.root);
    let observation = inspect_storage(&target);
    assert_current_direct(&observation, &pair);
    assert!(!observation
        .entries
        .iter()
        .any(|e| e.path.ends_with("foreign-sentinel")));
    assert!(!target.state_root.exists());
    assert_eq!(before, tree(&external.root));
}
#[test]
fn review_configured_storage_cannot_be_overridden_with_unselected_local_root() {
    let fixture = Fixture::new();
    fixture.active();
    let external = Fixture::new();
    external.active();
    let config = fixture.target.state_root.join("config.json");
    write_config(
        &config,
        &external.target.state_root.join("storage"),
        &fixture.root,
    );
    let mut target = fixture.target.clone();
    target.storage_root = Some(target.state_root.join("storage"));
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
}
// Fixture-only DOS/UNC spelling. Joining a canonical verbatim Windows
// prefix normalizes dot/parent components before the fixture can test raw
// address keys; an ordinary prefix preserves the intended distinct input.
#[cfg(windows)]
fn ordinary_windows_fixture_path(path: &Path) -> PathBuf {
    use std::path::Prefix;
    let Some(Component::Prefix(prefix)) = path.components().next() else {
        panic!("absolute Windows fixture prefix");
    };
    let mut result = match prefix.kind() {
        Prefix::VerbatimDisk(drive) => PathBuf::from(format!("{}:\\", char::from(drive))),
        Prefix::VerbatimUNC(server, share) => {
            let mut root = std::ffi::OsString::from(r"\\");
            root.push(server);
            root.push(r"\");
            root.push(share);
            root.push(r"\");
            PathBuf::from(root)
        }
        _ => return path.to_owned(),
    };
    for component in path.components() {
        if let Component::Normal(name) = component {
            result.push(name);
        }
    }
    assert_eq!(
        fs::canonicalize(&result).unwrap(),
        fs::canonicalize(path).unwrap()
    );
    result
}

#[test]
fn review_raw_config_direct_spelling_selects_matching_cache() {
    for address in ["./", "../"] {
        let owner = Fixture::new();
        let external = Fixture::new();
        let config_parent = if address == "../" {
            external.root.join("config")
        } else {
            external.root.clone()
        };
        fs::create_dir_all(&config_parent).unwrap();
        #[cfg(windows)]
        let config_parent = ordinary_windows_fixture_path(&config_parent);
        let raw_db = format!("{address}graph.ldb");
        let raw_manifest = format!("{address}manifest.json");
        let pair = DirectPair {
            database: config_parent.join(&raw_db),
            manifest: config_parent.join(&raw_manifest),
        };
        fs::write(&pair.database, b"raw addressed graph").unwrap();
        fs::write(
            &pair.manifest,
            serde_json::to_vec(&serde_json::json!({"files":{"a":{"artifact_key":"c".repeat(64)}}}))
                .unwrap(),
        )
        .unwrap();
        let raw_artifacts = direct_geometry::artifact_root(&pair);
        let artifact = raw_artifacts
            .join("cc")
            .join("c".repeat(64))
            .join("partition.json");
        fs::create_dir_all(artifact.parent().unwrap()).unwrap();
        fs::write(&artifact, b"raw-key cache").unwrap();
        let normalized = DirectPair {
            database: fs::canonicalize(&pair.database).unwrap(),
            manifest: fs::canonicalize(&pair.manifest).unwrap(),
        };
        assert_ne!(raw_artifacts, direct_geometry::artifact_root(&normalized));
        let config = config_parent.join("config.json");
        fs::write(&config,serde_json::to_vec(&serde_json::json!({"repo_root":owner.root,"database_path":raw_db,"manifest_path":raw_manifest})).unwrap()).unwrap();
        let mut target = owner.target.clone();
        target.config_path = Some(config);
        let before = tree(&external.root);
        let observation = inspect_storage(&target);
        assert!(
            observation.entries.iter().any(|e| e.path == artifact
                && e.category == InventoryCategory::ActiveCache
                && e.disposition == Disposition::Retain),
            "missing active raw-key cache for {address}: {:?}",
            observation.issues
        );
        assert_eq!(
            observe_binding(&target)
                .unwrap()
                .current_direct
                .unwrap()
                .database
                .as_os_str(),
            pair.database.as_os_str()
        );
        assert_eq!(before, tree(&external.root));
        assert!(!target.state_root.exists());
    }
}
fn overlapping_role_fixture(managed_inside_direct: bool) {
    let owner = Fixture::new();
    let external = Fixture::new();
    let parent = if managed_inside_direct {
        external.root.clone()
    } else {
        external.root.join("managed")
    };
    fs::create_dir_all(&parent).unwrap();
    let pair = DirectPair {
        database: parent.join("graph.ldb"),
        manifest: parent.join("manifest.json"),
    };
    fs::write(&pair.database, b"graph").unwrap();
    fs::write(&pair.manifest, br#"{"files":{}}"#).unwrap();
    let artifacts = direct_geometry::artifact_root(&pair);
    fs::create_dir_all(&artifacts).unwrap();
    let managed = if managed_inside_direct {
        artifacts.join("managed")
    } else {
        parent
    };
    fs::create_dir_all(managed.join("generations/gen-current")).unwrap();
    fs::write(
        managed.join("active.json"),
        br#"{"schema_version":2,"generation_id":"current"}"#,
    )
    .unwrap();
    fs::write(
        managed.join("generations/gen-current/manifest.json"),
        br#"{"files":{}}"#,
    )
    .unwrap();
    let config = external.root.join("config.json");
    fs::write(&config,serde_json::to_vec(&serde_json::json!({"repo_root":owner.root,"schema_version":3,"storage_root":managed,"database_path":pair.database,"manifest_path":pair.manifest})).unwrap()).unwrap();
    let mut target = owner.target.clone();
    target.config_path = Some(config);
    target.storage_root = Some(managed);
    target.direct_pair = Some(pair);
    let before = tree(&external.root);
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
    assert_eq!(observation.totals.directories, 0);
    assert!(observation
        .issues
        .iter()
        .any(|i| i == "managed_direct_storage_role_overlap"));
    assert_eq!(before, tree(&external.root));
}
#[test]
fn review_managed_root_inside_direct_cache_is_rejected() {
    overlapping_role_fixture(true);
}
#[test]
fn review_direct_cache_inside_managed_root_is_rejected() {
    overlapping_role_fixture(false);
}
#[test]
fn review_complete_root_reconciliation_is_insertion_order_independent() {
    let fixture = Fixture::new();
    fixture.active();
    let ancestor = fixture.target.state_root.clone();
    let descendant = ancestor.join("storage");
    for roots in [
        vec![descendant.clone(), ancestor.clone()],
        vec![ancestor.clone(), descendant.clone()],
    ] {
        let roots = reconcile_observation_roots(roots);
        assert_eq!(roots, vec![ancestor.clone()]);
        let memory =
            crate::storage::maintenance::collection::budget::CleanupMemory::new(8 * 1024 * 1024)
                .unwrap();
        let mut scan = Scan::new(&memory);
        for root in roots {
            scan.walk(&root);
        }
        let expected = tree(&ancestor)
            .values()
            .filter(|(stamp, _)| stamp.kind == 1)
            .count() as u64;
        assert_eq!(
            scan.entries.iter().map(|e| e.directories).sum::<u64>(),
            expected
        );
    }
}
#[cfg(unix)]
#[test]
fn review_config_storage_parent_traversal_cannot_erase_symlink_or_missing_component() {
    use std::os::unix::fs::symlink;
    for symlinked in [true, false] {
        let owner = Fixture::new();
        let external = Fixture::new();
        let config_parent = external.root.join("config");
        let actual_parent = external.root.join("actual");
        fs::create_dir_all(config_parent.join("storage")).unwrap();
        fs::create_dir_all(actual_parent.join("child")).unwrap();
        fs::create_dir_all(actual_parent.join("storage")).unwrap();
        fs::write(
            config_parent.join("storage/unconfigured-sibling"),
            b"must not observe",
        )
        .unwrap();
        fs::write(
            actual_parent.join("storage/raw-destination"),
            b"must not follow symlink",
        )
        .unwrap();
        if symlinked {
            symlink(actual_parent.join("child"), config_parent.join("hop")).unwrap();
        }
        let config = config_parent.join("config.json");
        fs::write(&config,serde_json::to_vec(&serde_json::json!({"schema_version":3,"repo_root":owner.root,"storage_root":"hop/../storage"})).unwrap()).unwrap();
        let mut target = owner.target.clone();
        target.config_path = Some(config);
        let before = tree(&external.root);
        let observation = inspect_storage(&target);
        assert_eq!(observation.status, InventoryStatus::Invalid);
        assert!(observation.entries.is_empty());
        assert!(observation
            .issues
            .iter()
            .any(|i| i == "configuration_storage_root_path_missing_or_symlinked"));
        assert_eq!(before, tree(&external.root));
    }
}
#[cfg(unix)]
#[test]
fn review_config_repository_parent_traversal_cannot_erase_symlink() {
    use std::os::unix::fs::symlink;
    let owner = Fixture::new();
    let external = Fixture::new();
    external.active();
    fs::create_dir(external.root.join("child")).unwrap();
    symlink(external.root.join("child"), owner.root.join("hop")).unwrap();
    let config = owner.root.join("external-config.json");
    fs::write(&config,serde_json::to_vec(&serde_json::json!({"schema_version":3,"repo_root":"hop/..","storage_root":external.target.state_root.join("storage")})).unwrap()).unwrap();
    let mut target = owner.target.clone();
    target.config_path = Some(config);
    let before = tree(&external.root);
    let observation = inspect_storage(&target);
    assert_eq!(observation.status, InventoryStatus::Invalid);
    assert!(observation.entries.is_empty());
    assert!(observation
        .issues
        .iter()
        .any(|i| i == "configuration_repo_root_path_missing_or_symlinked"));
    assert_eq!(before, tree(&external.root));
}
#[test]
fn review_real_directory_dot_parent_config_paths_remain_supported() {
    let owner = Fixture::new();
    let external = Fixture::new();
    external.active();
    fs::create_dir(owner.root.join("real-hop")).unwrap();
    fs::create_dir(external.target.state_root.join("real-hop")).unwrap();
    for storage in ["./storage", "real-hop/../storage"] {
        let config = external.target.state_root.join("bound-config.json");
        fs::write(&config,serde_json::to_vec(&serde_json::json!({"schema_version":3,"repo_root":owner.root.join("real-hop/.."),"storage_root":storage})).unwrap()).unwrap();
        let mut target = owner.target.clone();
        target.config_path = Some(config);
        let observation = inspect_storage(&target);
        assert_eq!(observation.active_generation.as_deref(), Some("current"));
        assert!(observation
            .entries
            .iter()
            .any(|e| e.path.ends_with("gen-current/graph.ldb")
                && e.category == InventoryCategory::ActiveGraph));
        assert!(!target.state_root.exists());
    }
}
