use crate::{domain, model, search};

#[test]
fn public_projection_and_search_paths_share_domain_types() {
    let projection: model::WikiProjection =
        domain::compiler::compile_projection(domain::compiler::CompileRequest::default());
    let index: search::SearchIndex = domain::search::SearchIndex::build(&projection);
    assert!(index.documents.is_empty());
}
