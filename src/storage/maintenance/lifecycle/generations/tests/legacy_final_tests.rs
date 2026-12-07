use crate::api::{execute_materialization, MaterializeOptions};
use crate::storage::layout::generation::file_evidence::stamp::stamp;
use crate::storage::layout::managed::ManagedLayout;
use crate::storage::locks::{self, RootedDirectory};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use {
    crate::storage::maintenance::lifecycle::generation_gate::files::generation::open_generation,
    crate::storage::maintenance::lifecycle::generation_gate::names::component::fixed_id,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::disposition::observe_generation_disposition,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::disposition::GenerationDisposition,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::read_legacy_final,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::LegacyFinal,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::name::ORIGIN_NAME,
};
#[test]
fn dc_generation_actual_verified_successor_closes_unreceipted_predecessor_without_minting_origin() {
    let base = std::env::temp_dir().join(format!(
        "dc-legacy-final-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir_all(base.join("src")).unwrap();
    let base = std::fs::canonicalize(base).unwrap();
    std::fs::write(base.join("src/lib.rs"), "pub fn old() {}\n").unwrap();
    let storage = base.join(".codebaseGraph/storage");
    let options = MaterializeOptions {
        source_root: Some(base.clone()),
        storage_root: Some(storage.clone()),
        mode: "full".into(),
        parallel: false,
        use_git: false,
        ..MaterializeOptions::default()
    };
    let (_, first) = execute_materialization(&options).unwrap();
    let first = first.active_generation.unwrap();
    let layout = ManagedLayout::new(&storage);
    let paths = layout.generation(&first).unwrap();
    // Model a real pre-receipt producer directory by removing only the
    // fixture's exact optional receipt. The successor and FINAL capability
    // are still constructed solely through the actual public API pipeline.
    let directory =
        RootedDirectory::open(paths.root(), locks::path_identity(paths.root()).unwrap()).unwrap();
    let origin = directory.open_readonly_file(ORIGIN_NAME).unwrap();
    directory
        .unlink_file(ORIGIN_NAME, locks::file_identity(&origin).unwrap())
        .unwrap();
    drop(origin);
    drop(directory);
    std::fs::write(base.join("src/lib.rs"), "pub fn successor() {let _v=7;}\n").unwrap();
    let (_, second) = execute_materialization(&options).unwrap();
    assert_ne!(second.active_generation.as_ref().unwrap(), &first);
    let root =
        RootedDirectory::open_readonly_root(&storage, locks::path_identity(&storage).unwrap())
            .unwrap();
    let directory = open_generation(
        &root,
        &fixed_id(&first).unwrap().0,
        fixed_id(&first).unwrap().1,
    )
    .unwrap();
    let (closed, bytes, _) = read_legacy_final(&directory, root.identity()).unwrap();
    assert_eq!(closed.generation, fixed_id(&first).unwrap().0);
    assert_eq!(
        closed.database.stamp_digest,
        stamp(&directory.open_readonly_file(b"graph.ldb").unwrap())
            .unwrap()
            .binding_digest()
    );
    assert!(LegacyFinal::decode(&bytes).is_some());
    assert!(!paths.root().join(".generation-origin").exists());
    assert!(!paths.root().join(".generation-final").exists());
    let memory = CleanupMemory::new(128 * 1024).unwrap();
    assert_eq!(
        observe_generation_disposition(layout.storage_root(), &paths, &memory).unwrap(),
        GenerationDisposition::Final
    );
    assert!(
        crate::storage::maintenance::lifecycle::ownership::DatabaseUseLease::acquire_shared(
            &paths.db_path()
        )
        .is_err()
    );
    assert!(crate::storage::managed::ManagedStore::new(layout)
        .open_read()
        .is_ok());
    std::fs::remove_dir_all(base).unwrap();
}
