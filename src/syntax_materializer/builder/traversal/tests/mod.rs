use super::*;

#[test]
fn file_label_uses_last_component() {
    assert_eq!(file::label("folder/sub/a.rs"), "a.rs");
}

#[test]
fn only_declarations_and_components_form_scopes() {
    assert!(scope::needed("Component"));
    assert!(!scope::needed("Assignment"));
}
