use super::*;

#[test]
fn existing_prefix_stops_at_first_missing_directory() {
    let path = std::env::temp_dir()
        .join(format!("missing-context-{}", std::process::id()))
        .join("..")
        .join("tail");
    let (_, tail) = prefix::split(&path);
    assert_eq!(tail.len(), 3);
}

#[test]
fn missing_identity_has_explicit_display() {
    assert_eq!(compare::display(None), "none");
}
