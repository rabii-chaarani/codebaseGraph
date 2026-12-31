use codebase_graph::{api::*, protocol::LanguageProfile};
use std::{fs, path::Path};

pub fn python(path: &str, source: &str) -> SyntaxInput {
    SyntaxInput {
        path: path.into(),
        source: source.into(),
        fingerprint: syntax_fingerprint("python").unwrap(),
        profile: LanguageProfile {
            language: "python".into(),
            grammar_package: "tree_sitter_python".into(),
            grammar_version: "tree_sitter_python@0.25.0".into(),
            suffixes: vec![".py".into()],
            root_node_types: vec!["module".into()],
        },
    }
}

fn contents(path: &Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    let mut files = vec![];
    for entry in fs::read_dir(path).unwrap() {
        let item = entry.unwrap().path();
        if item.is_dir() {
            files.extend(contents(&item));
        } else {
            files.push((item.clone(), fs::read(&item).unwrap()));
        }
    }
    files.sort();
    files
}

pub fn fixture(name: &str, files: Vec<SyntaxInput>, run: impl FnOnce(&SyntaxSnapshot)) {
    let root = std::env::temp_dir().join(format!("sem-{name}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    refresh_syntax(&root, || Ok(files)).unwrap();
    let snap = SyntaxSnapshot::open(&root).unwrap();
    let before = contents(&root);
    run(&snap);
    assert_eq!(contents(&root), before);
    drop(snap);
    fs::remove_dir_all(root).unwrap();
}
