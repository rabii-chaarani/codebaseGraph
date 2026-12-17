use super::*;
#[test]
fn authored_index_kind_is_preserved() {
    assert_eq!(
        source::document_kind(BundleEntryKind::Index),
        SourceDocumentKind::Index
    );
}
#[test]
fn memory_limit_defaults_and_caps_at_twenty() {
    for (input, want) in [(0, 20), (1, 1), (21, 20)] {
        assert_eq!(query::recall_limit(input), want);
    }
}
