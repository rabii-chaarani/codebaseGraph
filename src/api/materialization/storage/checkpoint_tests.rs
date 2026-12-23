use super::*;

fn destination() -> (PathBuf, DirectLayout, PathBuf) {
    let root = crate::test_paths::unique_temp_dir("direct-checkpoint");
    fs::create_dir(&root).unwrap();
    let layout = DirectLayout::new(root.join("graph.ldb"), root.join("manifest.json"));
    let checkpoint = root.join(".graph.ldb.candidate.wal.checkpoint");
    (root, layout, checkpoint)
}

fn candidate(layout: &DirectLayout) -> [u8; 25] {
    let path = layout.db_candidate_path();
    {
        let db = crate::db_writer::open_ladybug_database_with_threads(&path, false, 1).unwrap();
        let conn = crate::db_writer::connect_ladybug_database(&db).unwrap();
        conn.query("CREATE NODE TABLE T(id STRING PRIMARY KEY)")
            .unwrap();
        conn.query("CHECKPOINT").unwrap();
    }
    let mut header = [0; 25];
    header[..16].copy_from_slice(&fs::read(path).unwrap()[28..44]);
    header[16] = 1;
    header
}

#[test]
fn abort_discards_only_current_checkpoint_and_allows_independent_retry() {
    let (root, layout, wal) = destination();
    let store = DirectStore::new(layout.clone()).unwrap();
    let session = store.begin_write().unwrap();
    let header = reserved(&session, &layout);
    fs::write(&wal, header).unwrap();
    let foreign = root.join("graph.ldb.wal.checkpoint");
    fs::write(&foreign, header).unwrap();
    cleanup_direct_candidate(&session).unwrap();
    assert!(!wal.exists());
    cleanup_direct_candidate(&session).unwrap();
    drop(session);
    drop(store.begin_write().unwrap());
    assert_eq!(fs::read(foreign).unwrap(), header);
    fs::remove_dir_all(root).unwrap();
}

mod unbound;
#[test]
fn admission_does_not_adopt_an_orphan_checkpoint() {
    let (root, layout, wal) = destination();
    let store = DirectStore::new(layout.clone()).unwrap();
    fs::write(&wal, candidate(&layout)).unwrap();
    assert!(store.begin_write().is_err());
    assert!(layout.db_candidate_path().is_file());
    assert!(wal.is_file());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn no_op_session_never_adopts_matching_files_created_after_admission() {
    let (root, layout, wal) = destination();
    let store = DirectStore::new(layout.clone()).unwrap();
    let session = store.begin_write().unwrap();
    let header = candidate(&layout);
    fs::write(&wal, header).unwrap();
    assert!(cleanup_direct_candidate(&session).is_err());
    drop(session);
    assert_eq!(fs::read(wal).unwrap(), header);
    assert!(layout.db_candidate_path().is_file());
    fs::remove_dir_all(root).unwrap();
}

fn reserved(session: &DirectWriteSession, layout: &DirectLayout) -> [u8; 25] {
    let reservation = session.candidate_reservation().unwrap();
    let pin = reservation.reserve(&layout.db_candidate_path()).unwrap();
    let header = candidate(layout);
    reservation.schema_complete(pin).unwrap();
    header
}

#[cfg(unix)]
mod permissions;
mod interrupted;
