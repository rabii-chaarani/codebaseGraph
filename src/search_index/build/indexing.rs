use super::*;

pub(super) fn populate(
    schema: SearchSchema,
    request: SearchIndexBuildRequest<'_>,
    occurrences: &mut OccurrenceSorter,
    docs: &mut Documents,
) -> Result<(u64, u64), NativeError> {
    let mut counts = Counts::default();
    let mut index_order = 0_u32;
    for index in schema.search_indexes {
        let layer = SearchLayer::from_schema(&index.layer);
        for node_type in index.node_types {
            for staged_path in StagedNodeChunks::new(request.staging_dir, &node_type) {
                stream_staged_nodes(&staged_path, |node| {
                    let length =
                        tokens::collect(&node, &index.fields, occurrences, counts.documents)?;
                    let document = document(node.id, &node_type, index_order, layer);
                    docs.append(&document, length)?;
                    counts.add(length)
                })?;
            }
            index_order = index_order.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("search index order overflow".to_string())
            })?;
        }
    }

    Ok((counts.documents, counts.tokens))
}
fn document(id: String, node_type: &str, index_order: u32, layer: SearchLayer) -> SearchDocument {
    SearchDocument {
        id,
        node_type: node_type.to_owned(),
        index_order,
        layer,
    }
}
