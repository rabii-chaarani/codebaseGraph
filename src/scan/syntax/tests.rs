use super::*;
use crate::test_paths::unique_temp_dir;
use std::{fs, path::Path};

fn fixture(check: impl FnOnce(&Path, NativeSyntaxMaterializationRequest)) {
    let space = unique_temp_dir("syntax-selection");
    let root = space.join("repo");
    fs::create_dir_all(&root).unwrap();
    let request = crate::protocol::test_request(
        &root,
        &root.join("state"),
        &root.join("objects"),
        None,
        vec!["a.rs".into()],
    );
    check(&root, request);
    fs::remove_dir_all(space).unwrap();
}

#[test]
fn complete_refresh_keeps_exact_source_and_grammar_despite_hints() {
    fixture(|root, request| {
        let text = "const café = <p />;\r\n";
        fs::create_dir(root.join("a")).unwrap();
        fs::write(root.join("a/例.TSX"), text).unwrap();
        fs::write(root.join("a.rs"), "").unwrap();
        for name in ["doc.md", "doc.MDX", "unknown.bin"] {
            fs::write(root.join(name), [255]).unwrap();
        }
        let files = collect(&request).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "a.rs");
        assert_eq!(files[1].path, "a/例.TSX");
        assert_eq!(files[1].profile.language, "tsx");
        assert_eq!(files[1].source, text);
        assert!(files.iter().all(|f| f.profile.capture_mappings.is_empty()));
        assert!(!root.join("state").exists());
    });
}

#[test]
fn excluded_and_ignored_sources_are_never_decoded() {
    fixture(|root, mut request| {
        request.include_patterns = vec!["*.rs".into()];
        request.exclude_patterns = vec!["skip.rs".into()];
        request.ignore_patterns = vec!["hidden/".into()];
        request.excluded_parts = vec!["target".into()];
        for name in ["skip.rs", "other.py", "hidden/b.rs", "target/t.rs"] {
            let path = root.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, [255]).unwrap();
        }
        fs::write(root.join("kept.rs"), "fn kept() {}").unwrap();
        let files = collect(&request).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "kept.rs");
    });
}

#[test]
fn generated_output_requires_explicit_selection() {
    fixture(|root, mut request| {
        fs::create_dir(root.join("dist-app")).unwrap();
        fs::write(root.join("dist-app/out.wat"), "(module)").unwrap();
        fs::write(root.join("input.wat"), "(module)").unwrap();
        let files = collect(&request).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "input.wat");
        request.include_patterns = vec!["dist-app/**".into()];
        assert_eq!(collect(&request).unwrap()[0].path, "dist-app/out.wat");
    });
}

#[test]
fn literal_parser_exclusion_retains_other_c_sources() {
    fixture(|root, mut request| {
        let path = "vendor/tree-sitter-wat/src/parser.c";
        request.ignore_patterns.push(path.into());
        fs::create_dir_all(root.join("vendor/tree-sitter-wat/src")).unwrap();
        fs::write(root.join(path), [255]).unwrap();
        fs::write(root.join("parser.c"), "int parse(void);").unwrap();
        let files = collect(&request).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "parser.c");
    });
}

#[test]
fn reject_unreadable_input_and_unavailable_root() {
    fixture(|root, mut request| {
        fs::write(root.join("bad.rs"), [255]).unwrap();
        assert!(collect(&request).is_err());
        request.source_root = root.join("missing").to_string_lossy().into_owned();
        assert!(collect(&request).is_err());
    });
}

#[cfg(unix)]
#[test]
fn external_links_never_enter_inventory() {
    use std::os::unix::fs::symlink;
    fixture(|root, request| {
        let outside = root.parent().unwrap().join("outside");
        fs::create_dir(&outside).unwrap();
        let file = outside.join("secret.rs");
        fs::write(&file, "fn secret() {}").unwrap();
        symlink(&outside, root.join("linked")).unwrap();
        symlink(&file, root.join("link.rs")).unwrap();
        assert!(collect(&request).unwrap().is_empty());
        fs::hard_link(&file, root.join("alias.rs")).unwrap();
        assert!(collect(&request).is_err());
    });
}
