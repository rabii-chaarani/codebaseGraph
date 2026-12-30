use super::*;
use crate::db_writer::{with_phase_workspace_scope, with_reserved_schema};
use crate::error::NativeError;

#[test]
fn interrupted_schema_preserves_primary_and_retries_only_its_own_checkpoint() {
    for case in ["replaced", "unstarted", "initialized"] {
        let (root, layout, wal) = destination();
        let store = DirectStore::new(layout.clone()).unwrap();
        let session = store.begin_write().unwrap();
        let path = layout.db_candidate_path();
        let result = with_phase_workspace_scope(
            session.phase_workspace_root(),
            None,
            session.candidate_reservation(),
            || {
                with_reserved_schema(&path, || {
                    stage_failure(case, &root, &layout, &wal);
                    Err::<(), _>(NativeError::InvalidInput("schema interrupted".into()))
                })
            },
        );
        assert!(matches!(result, Err(NativeError::InvalidInput(s)) if s == "schema interrupted"));
        let own = case == "initialized";
        assert_eq!(cleanup_direct_candidate(&session).is_ok(), own, "{case}");
        drop(session);
        assert_eq!(wal.exists(), !own);
        assert_eq!(path.exists(), !own);
        assert_eq!(store.begin_write().is_ok(), own);
        fs::remove_dir_all(root).unwrap();
    }
}

fn stage_failure(case: &str, root: &Path, layout: &DirectLayout, wal: &Path) {
    let path = layout.db_candidate_path();
    if case == "unstarted" {
        fs::write(wal, [0; 25]).unwrap();
    } else {
        fs::write(wal, candidate(layout)).unwrap();
    }
    if case == "replaced" {
        let original = root.join("original");
        fs::rename(&path, &original).unwrap();
        fs::copy(original, &path).unwrap();
    }
}
