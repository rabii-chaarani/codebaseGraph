use super::*;

#[test]
fn selector_keeps_direct_paths() {
    let opts = MaterializeOptions {
        db: Some("db".into()),
        manifest: Some("manifest".into()),
        ..Default::default()
    };
    let selected = opts.selector();
    assert_eq!(selected.db_path, opts.db);
    assert_eq!(selected.manifest_path, opts.manifest);
}
