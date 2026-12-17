use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{diagnostic::Diagnostic, WIKI_SCHEMA_VERSION};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WikiProjection {
    pub schema_version: u32,
    pub generated_at: String,
    pub source_revision: Option<String>,
    pub bundles: Vec<Bundle>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Bundle {
    pub id: String,
    pub root_path: String,
    pub okf_version: String,
    pub title: String,
    pub source_revision: Option<String>,
    pub directories: Vec<Directory>,
    pub concepts: Vec<Concept>,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Directory {
    pub path: String,
    pub title: String,
    pub description: Option<String>,
    pub index_source: IndexSource,
    pub body_markdown: String,
    pub child_directories: Vec<String>,
    pub concept_ids: Vec<String>,
    pub log_entries: Vec<LogEntry>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IndexSource {
    Authored,
    #[default]
    Synthetic,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Concept {
    pub id: String,
    pub bundle_id: String,
    pub source_path: String,
    #[serde(rename = "type")]
    pub concept_type: String,
    pub title: Option<String>,
    pub description: Option<String>,
    pub resource: Option<String>,
    pub tags: Vec<String>,
    pub timestamp: Option<String>,
    pub extensions: BTreeMap<String, Value>,
    pub body_markdown: String,
    pub headings: Vec<Heading>,
    pub outbound_links: Vec<Link>,
    pub backlinks: Vec<Link>,
    pub citations: Vec<Citation>,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Heading {
    pub level: u8,
    pub id: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Link {
    pub source_id: String,
    pub raw_href: String,
    pub normalized_target_id: Option<String>,
    pub fragment: Option<String>,
    pub status: LinkStatus,
    pub context: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkStatus {
    Resolved,
    Broken,
    External,
    Rejected,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Citation {
    pub number: u32,
    pub text: String,
    pub href: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct LogEntry {
    pub scope_path: String,
    pub date: String,
    pub category: String,
    pub text: String,
    pub links: Vec<String>,
}

mod normalize;
#[cfg(test)]
mod tests;
