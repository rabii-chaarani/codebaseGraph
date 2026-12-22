use super::*;
#[test]
fn unbound_or_journaled_checkpoint_preserves_the_unpublished_pair() {
    for reason in [
        "wrong-id",
        "truncated",
        "journal",
        "hardlink",
        "replacement",
    ] {
        let (root, layout, wal) = destination();
        let store = DirectStore::new(layout.clone()).unwrap();
        let session = store.begin_write().unwrap();
        let mut header = reserved(&session, &layout);
        if reason == "wrong-id" {
            header[0] ^= 1;
        }
        fs::write(&wal, header).unwrap();
        substitute(reason, &root, &layout, &wal, &header);
        assert!(cleanup_direct_candidate(&session).is_err(), "{reason}");
        drop(session);
        assert!(
            wal.is_file() && layout.db_candidate_path().is_file(),
            "{reason}"
        );
        fs::remove_dir_all(root).unwrap();
    }
}

fn substitute(reason: &str, root: &Path, layout: &DirectLayout, wal: &Path, header: &[u8]) {
    match reason {
        "replacement" => {
            let path = layout.db_candidate_path();
            fs::rename(&path, root.join("old")).unwrap();
            fs::copy(root.join("old"), path).unwrap();
        }
        "journal" => fs::write(layout.journal_path(), b"pending").unwrap(),
        "hardlink" => fs::hard_link(wal, root.join("alias")).unwrap(),
        "truncated" => fs::write(wal, &header[..16]).unwrap(),
        _ => {}
    }
}
