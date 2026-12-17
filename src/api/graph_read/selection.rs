use super::*;
pub(super) fn select_search_hits(
    options: &GraphSearchRequest,
    mut semantic_hits: Vec<SearchHitRow>,
    mut syntax_hits: Vec<SearchHitRow>,
) -> Vec<SearchHitRow> {
    sort_search_hits(&mut semantic_hits, &options.query);
    sort_search_hits(&mut syntax_hits, &options.query);
    match options.layer.as_str() {
        "syntax" => syntax_hits.into_iter().take(options.limit).collect(),
        "hybrid" => {
            let semantic_count = semantic_hits.len().min(options.limit);
            semantic_hits
                .into_iter()
                .take(semantic_count)
                .chain(
                    syntax_hits
                        .into_iter()
                        .take(options.limit.saturating_sub(semantic_count)),
                )
                .collect()
        }
        _ => semantic_hits.into_iter().take(options.limit).collect(),
    }
}

pub(super) fn sort_search_hits(hits: &mut Vec<SearchHitRow>, query: &str) {
    rank_search_hits(hits, query);
    hits.sort_by(|left, right| {
        right
            .rank_score
            .partial_cmp(&left.rank_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| left.index_order.cmp(&right.index_order))
            .then_with(|| left.path.cmp(&right.path))
            .then_with(|| left.line_start.cmp(&right.line_start))
            .then_with(|| left.id.cmp(&right.id))
    });
    hits.dedup_by(|left, right| left.id == right.id);
}
