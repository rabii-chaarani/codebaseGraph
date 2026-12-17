use super::*;
#[test]
fn memory_paths_must_match_kind_and_have_one_stem() {
    assert!(guidance::check_path("memory/facts/id-1.md", "facts").is_ok());
    for path in [
        "memory/notes/id.md",
        "memory/facts/sub/id.md",
        "memory/facts/.md",
    ] {
        assert!(guidance::check_path(path, "facts").is_err());
    }
}
