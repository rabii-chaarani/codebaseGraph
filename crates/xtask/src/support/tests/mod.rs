#[test]
fn repository_walk_skips_generated_paths_but_archive_walk_includes_them() {
    use std::fs;
    let root = super::unique_temp_dir("walk").unwrap();
    for dir in [".git", "target", ".codebaseGraph", ".kwiki", "src"] {
        fs::create_dir(root.join(dir)).unwrap();
        fs::write(root.join(dir).join("item"), "").unwrap();
    }
    assert_eq!(super::walk::files_under(&root), [root.join("src/item")]);
    assert_eq!(super::walk::all_files_under(&root).len(), 5);
    fs::remove_dir_all(root).unwrap();
}
