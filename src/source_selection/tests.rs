use super::*;

fn selection<'a>(
    excluded_parts: &'a BTreeSet<String>,
    includes: &'a [String],
    excludes: &'a [String],
    ignores: &'a [String],
) -> SourceSelection<'a> {
    SourceSelection::new(excluded_parts, includes, excludes, ignores)
}

#[test]
fn preserves_basename_and_separator_pattern_semantics() {
    let excluded = BTreeSet::new();
    let includes = vec!["*.rs".to_string()];
    let empty = Vec::new();
    let selected = selection(&excluded, &includes, &empty, &empty);
    assert!(selected.includes_file("src/main.rs"));
    assert!(!selected.includes_file("src/main.txt"));

    let includes = vec!["src/".to_string()];
    let selected = selection(&excluded, &includes, &empty, &empty);
    assert!(selected.includes_file("src/main.rs"));
    assert!(!selected.includes_file("src-other/main.rs"));
}

#[test]
fn generated_paths_require_explicit_inclusion_and_preserve_descendants() {
    let excluded = BTreeSet::new();
    let empty = Vec::new();
    let selected = selection(&excluded, &empty, &empty, &empty);
    assert!(!selected.includes_file(".kwiki/site/index.html"));
    assert!(!selected.should_descend(".kwiki"));
    assert!(!selected.includes_file("dist-build/output.rs"));

    let includes = vec![".kwiki/site/*.html".to_string()];
    let selected = selection(&excluded, &includes, &empty, &empty);
    assert!(selected.should_descend(".kwiki"));
    assert!(selected.should_descend(".kwiki/site"));
    assert!(selected.includes_file(".kwiki/site/index.html"));
}

#[test]
fn wildcard_prefix_keeps_a_directory_that_can_match_across_separators() {
    let excluded = BTreeSet::new();
    let includes = vec!["src/foo*.rs".to_string()];
    let empty = Vec::new();
    let selected = selection(&excluded, &includes, &empty, &empty);

    assert!(selected.should_descend("src/foobar"));
    assert!(selected.includes_file("src/foobar/item.rs"));
}

#[test]
fn dist_prefix_filters_generated_directories_but_not_source_filenames() {
    let excluded = BTreeSet::new();
    let empty = Vec::new();
    let selected = selection(&excluded, &empty, &empty, &empty);

    assert!(!selected.should_descend("dist-build"));
    assert!(!selected.includes_file("dist-build/output.rs"));
    assert!(selected.includes_file("src/dist-helper.rs"));
}

#[test]
fn hard_exclusions_cannot_be_overridden() {
    let excluded = BTreeSet::from(["target".to_string()]);
    let includes = vec!["target/**/*.rs".to_string()];
    let empty = Vec::new();
    let selected = selection(&excluded, &includes, &empty, &empty);
    assert!(!selected.should_descend("target"));
    assert!(!selected.includes_file("target/debug/build.rs"));
}

#[test]
fn excludes_prune_only_when_the_directory_boundary_is_proven() {
    let excluded = BTreeSet::new();
    let empty = Vec::new();
    let excludes = vec!["generated/".to_string()];
    let selected = selection(&excluded, &empty, &excludes, &empty);
    assert!(!selected.should_descend("generated"));
    assert!(selected.should_descend("generated-other"));
}

#[test]
fn paths_and_patterns_keep_platform_and_wildcard_semantics() {
    let excluded = BTreeSet::new();
    let includes = [r"src\?\*.rs".into()];
    let selected = selection(&excluded, &includes, &[], &[]);
    assert!(selected.should_descend("src"));
    assert!(selected.includes_file(r"src\a\b\c.rs"));
    assert!(!selected.includes_file("src/ab/c.rs"));
}
