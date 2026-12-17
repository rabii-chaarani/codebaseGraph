//! Concept-aware deterministic search.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Citation, Concept, Heading, WikiProjection};

pub const EXACT_CONCEPT_ID_BOOST: u32 = 1_000;
pub const EXACT_TITLE_BOOST: u32 = 980;
pub const PREFIX_CONCEPT_ID_BOOST: u32 = 760;
pub const PREFIX_TITLE_BOOST: u32 = 740;
pub const TITLE_TERM_BOOST: u32 = 520;
pub const TYPE_TERM_BOOST: u32 = 460;
pub const TAG_TERM_BOOST: u32 = 430;
pub const DESCRIPTION_TERM_BOOST: u32 = 260;
pub const HEADING_TERM_BOOST: u32 = 230;
pub const EXTENSION_TERM_BOOST: u32 = 210;
pub const CITATION_TERM_BOOST: u32 = 180;
pub const BODY_TERM_BOOST: u32 = 140;
pub const MAX_SNIPPET_LEN: usize = 160;
pub const SNIPPET_RADIUS: usize = 48;

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchIndex {
    pub documents: Vec<SearchDocument>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchDocument {
    pub bundle_id: String,
    pub concept_id: String,
    pub concept_type: String,
    pub title: String,
    pub description: Option<String>,
    pub tags: Vec<String>,
    pub source_path: String,
    pub headings: Vec<Heading>,
    pub body_markdown: String,
    pub citations: Vec<Citation>,
    pub scalar_extensions: Vec<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct SearchQuery {
    pub text: String,
    pub bundle: Option<String>,
    pub concept_type: Option<String>,
    pub tags: Vec<String>,
    pub limit: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchResult {
    pub bundle_id: String,
    pub concept_id: String,
    pub concept_type: String,
    pub title: String,
    pub score: u32,
    pub matched_fields: Vec<String>,
    pub snippet: Option<String>,
}

mod filters;
mod index;
mod ranking;
mod snippet;
mod terms;
#[derive(Default)]
struct SearchFilters {
    bundle: Option<String>,
    concept_type: Option<String>,
    tags: BTreeSet<String>,
}

mod highlight;
mod score;
#[derive(Default)]
struct Score {
    total: u32,
    fields: BTreeSet<String>,
}
use ranking::score_document;
use snippet::build_snippet;
use terms::scalar_extension_terms;
#[cfg(test)]
mod tests;
impl SearchQuery {
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            limit: 20,
            ..Self::default()
        }
    }
}

fn tokenize(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .map(normalize_text)
        .filter(|token| seen.insert(token.clone()))
        .collect()
}

fn normalize_text(text: &str) -> String {
    text.trim().to_ascii_lowercase()
}

fn citation_text(citation: &Citation) -> String {
    match &citation.href {
        Some(href) => format!("{} {}", citation.text, href),
        None => citation.text.clone(),
    }
}
