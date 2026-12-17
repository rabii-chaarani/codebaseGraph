use super::*;
#[test]
fn authored_index_kind_is_preserved() {
    assert_eq!(
        source::document_kind(BundleEntryKind::Index),
        SourceDocumentKind::Index
    );
}
