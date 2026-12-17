use super::*;

#[test]
fn nested_manifest_round_trip() {
    let dir = std::env::temp_dir().join(format!("cbg-manifest-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("nested/manifest.json");
    let manifest = NativeManifest {
        schema_version: 1,
        ontology: "example".into(),
        parser_version: "1".into(),
        graph_build_digest: None,
        search_backend: None,
        files: BTreeMap::new(),
    };
    persist(&path, &manifest).unwrap();
    assert_eq!(read_manifest(&path).unwrap(), manifest);
    assert!(fs::read_to_string(&path).unwrap().ends_with('\n'));
    fs::remove_dir_all(dir).unwrap();
}
