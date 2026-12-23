use super::*;
use std::os::unix::fs::PermissionsExt;

#[test]
fn reservation_preserves_native_database_permissions() {
    const CHILD: &str = "CBG_TEST_DATABASE_UMASK";
    if std::env::var_os(CHILD).is_none() {
        for mask in ["022", "027", "077"] {
            let script = r#"umask "$1" && exec "$2" reservation_preserves_native_database_permissions --test-threads=1"#;
            let status = std::process::Command::new("sh")
                .args(["-c", script, "test", mask])
                .arg(std::env::current_exe().unwrap())
                .env(CHILD, mask)
                .status()
                .unwrap();
            assert!(status.success(), "umask {mask}");
        }
        return;
    }
    let (root, layout, _) = destination();
    let store = DirectStore::new(layout.clone()).unwrap();
    let session = store.begin_write().unwrap();
    let native = DirectLayout::new(root.join("native.ldb"), root.join("native.json"));
    candidate(&native);
    reserved(&session, &layout);
    let mode = |layout: &DirectLayout| {
        fs::metadata(layout.db_candidate_path())
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    };
    assert_eq!(mode(&layout), mode(&native));
    drop(session);
    fs::remove_dir_all(root).unwrap();
}
