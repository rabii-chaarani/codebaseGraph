use super::*;

pub(super) fn boost(value: &str, query: &str, exact: u32, prefix: u32) -> u32 {
    if value == query {
        exact
    } else if value.starts_with(query) {
        prefix
    } else {
        0
    }
}
fn identity_score(document: &SearchDocument, normalized_query: &str, tokens: &[String]) -> Score {
    let concept_id = normalize_text(&document.concept_id);
    let title = normalize_text(&document.title);
    let mut rank = Score::default();
    rank.add(
        "concept_id",
        boost(
            &concept_id,
            normalized_query,
            EXACT_CONCEPT_ID_BOOST,
            PREFIX_CONCEPT_ID_BOOST,
        ),
    );
    rank.add(
        "title",
        boost(
            &title,
            normalized_query,
            EXACT_TITLE_BOOST,
            PREFIX_TITLE_BOOST,
        ),
    );
    rank.terms("title", TITLE_TERM_BOOST, tokens, &[title]);
    rank
}
pub(super) fn score_document(
    document: &SearchDocument,
    normalized_query: &str,
    tokens: &[String],
) -> Option<SearchResult> {
    let mut rank = identity_score(document, normalized_query, tokens);
    score_fields(&mut rank, document, tokens);
    let Score {
        total: score,
        fields: matched_fields,
    } = rank;
    if score == 0 {
        return None;
    }

    let snippet = build_snippet(document, normalized_query, tokens);
    Some(SearchResult {
        bundle_id: document.bundle_id.clone(),
        concept_id: document.concept_id.clone(),
        concept_type: document.concept_type.clone(),
        title: document.title.clone(),
        score,
        matched_fields: matched_fields.into_iter().collect(),
        snippet,
    })
}

fn score_fields(rank: &mut Score, document: &SearchDocument, tokens: &[String]) {
    let tags = document
        .tags
        .iter()
        .map(|s| normalize_text(s))
        .collect::<Vec<_>>();
    rank.terms("tag", TAG_TERM_BOOST, tokens, &tags);
    rank.terms(
        "type",
        TYPE_TERM_BOOST,
        tokens,
        &[normalize_text(&document.concept_type)],
    );
    rank.terms(
        "body",
        BODY_TERM_BOOST,
        tokens,
        &[normalize_text(&document.body_markdown)],
    );
    if let Some(desc) = &document.description {
        rank.terms(
            "description",
            DESCRIPTION_TERM_BOOST,
            tokens,
            &[normalize_text(desc)],
        );
    }
    score_metadata(rank, document, tokens);
}
fn score_metadata(rank: &mut Score, document: &SearchDocument, tokens: &[String]) {
    let headings = document
        .headings
        .iter()
        .map(|heading| normalize_text(&heading.text))
        .collect::<Vec<_>>();
    let citations = document
        .citations
        .iter()
        .map(citation_text)
        .map(|text| normalize_text(&text))
        .collect::<Vec<_>>();
    let extensions = document
        .scalar_extensions
        .iter()
        .map(|value| normalize_text(value))
        .collect::<Vec<_>>();

    rank.terms("heading", HEADING_TERM_BOOST, tokens, &headings);
    rank.terms("extension", EXTENSION_TERM_BOOST, tokens, &extensions);
    rank.terms("citation", CITATION_TERM_BOOST, tokens, &citations);
}
