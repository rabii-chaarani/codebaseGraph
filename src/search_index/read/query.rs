use super::*;

pub(super) fn layer(layer: &str) -> Result<SearchLayer, NativeError> {
    let requested_layer = match layer {
        "semantic" => SearchLayer::Semantic,
        "syntax" => SearchLayer::Syntax,
        _ => {
            return Err(NativeError::InvalidInput(format!(
                "sidecar search requires semantic or syntax layer, received {layer}"
            )))
        }
    };
    Ok(requested_layer)
}
pub(super) fn terms(query: &str) -> Result<BTreeSet<String>, NativeError> {
    let mut query_terms = BTreeSet::new();
    tokenize(query, |term| {
        if query_terms.len() < MAX_QUERY_TERMS || query_terms.contains(&term) {
            query_terms.insert(term);
        }
        Ok(())
    })?;
    Ok(query_terms)
}
