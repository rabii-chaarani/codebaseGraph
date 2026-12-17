//! Repository-scoped durable memory stored as typed OKF concepts.

use serde::{Deserialize, Serialize};
use yaml_serde::Value as YamlValue;

use crate::model::Concept;

pub const AGENT_MEMORY_TYPE: &str = "agent-memory";
pub const AGENT_MEMORY_EXTENSION: &str = "agent_memory";
pub const AGENT_MEMORY_VERSION: u32 = 1;
pub const REPOSITORY_MEMORY_SCOPE: &str = "repository";

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryKind {
    Semantic,
    Episodic,
    Procedural,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    Candidate,
    Active,
    Superseded,
    Quarantined,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MemorySource {
    pub kind: String,
    pub reference: String,
    pub content_hash: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryTransition {
    pub from: MemoryStatus,
    pub to: MemoryStatus,
    pub actor: String,
    pub at: String,
    pub reason: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgentMemoryMetadata {
    pub version: u32,
    pub kind: MemoryKind,
    pub scope: String,
    pub status: MemoryStatus,
    pub owner: String,
    pub created_at: String,
    pub last_verified_at: Option<String>,
    pub verified_by: Option<String>,
    pub review_after: Option<String>,
    #[serde(default)]
    pub supersedes: Vec<String>,
    pub superseded_by: Option<String>,
    pub sources: Vec<MemorySource>,
    #[serde(default)]
    pub history: Vec<MemoryTransition>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordMemoryRequest {
    pub bundle_id: String,
    pub memory_id: String,
    pub kind: MemoryKind,
    pub title: String,
    pub description: Option<String>,
    pub body_markdown: String,
    pub owner: String,
    pub created_at: String,
    pub sources: Vec<MemorySource>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub review_after: Option<String>,
    #[serde(default)]
    pub supersedes: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecallMemoryRequest {
    pub bundle_id: String,
    pub text: String,
    #[serde(default)]
    pub kinds: Vec<MemoryKind>,
    #[serde(default = "default_recall_limit")]
    pub limit: usize,
}

const fn default_recall_limit() -> usize {
    20
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransitionMemoryRequest {
    pub bundle_id: String,
    pub memory_id: String,
    pub to_status: MemoryStatus,
    pub actor: String,
    pub transitioned_at: String,
    pub reason: String,
    pub replacement_id: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MemoryRecord {
    pub bundle_id: String,
    pub memory_id: String,
    pub concept_id: String,
    pub source_path: String,
    pub kind: MemoryKind,
    pub status: MemoryStatus,
    pub title: String,
    pub description: Option<String>,
    pub body_markdown: String,
    pub owner: String,
    pub created_at: String,
    pub last_verified_at: Option<String>,
    pub verified_by: Option<String>,
    pub review_after: Option<String>,
    pub supersedes: Vec<String>,
    pub superseded_by: Option<String>,
    pub sources: Vec<MemorySource>,
    pub history: Vec<MemoryTransition>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MemoryRecallResult {
    pub bundle_id: String,
    pub memory_id: String,
    pub concept_id: String,
    pub source_path: String,
    pub kind: MemoryKind,
    pub status: MemoryStatus,
    pub title: String,
    pub description: Option<String>,
    pub body_markdown: String,
    pub owner: String,
    pub created_at: String,
    pub last_verified_at: Option<String>,
    pub verified_by: Option<String>,
    pub review_after: Option<String>,
    pub supersedes: Vec<String>,
    pub superseded_by: Option<String>,
    pub sources: Vec<MemorySource>,
    pub score: u32,
    pub matched_fields: Vec<String>,
    pub snippet: Option<String>,
}

mod identity;
mod kind;
mod status;
mod yaml;
pub(crate) use yaml::*;
mod metadata;
mod recall;
mod record;
mod replacement;
mod request;
mod sources;
#[cfg(test)]
mod tests;
mod transition;
mod update;
mod validation;
use identity::memory_id_from_concept;
pub(crate) use identity::{memory_page_path, validate_memory_id};
pub(crate) use metadata::*;
pub(crate) use record::*;
pub(crate) use request::validate_record_request;
pub(crate) use transition::apply_transition;
fn require_non_empty(field: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{field} must not be empty"))
    } else {
        Ok(())
    }
}
