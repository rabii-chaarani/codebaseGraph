use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// Return an uncreated path so tests can choose their own creation semantics.
pub(crate) fn unique_temp_dir(prefix: &str) -> PathBuf {
    let parent = std::env::temp_dir();
    // macOS TMPDIR commonly traverses the /var alias. Keep the leaf uncreated.
    #[cfg(unix)]
    let parent = parent.canonicalize().expect("resolve temporary parent");
    parent.join(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after epoch")
            .as_nanos()
    ))
}

#[cfg(unix)]
#[test]
fn test_leaf_has_a_physical_parent_and_remains_uncreated() {
    let leaf = unique_temp_dir("physical-parent");
    assert_eq!(
        leaf.parent().unwrap(),
        std::env::temp_dir().canonicalize().unwrap()
    );
    assert!(!leaf.try_exists().unwrap());
}
