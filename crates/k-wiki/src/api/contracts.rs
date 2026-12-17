use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{authoring, diagnostic::Diagnostic, memory, model, search::SearchResult};
mod conversions;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationProfile {
    Consume,
    Conformant,
    Recommended,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "operation", content = "request", rename_all = "snake_case")]
pub enum WikiOperationRequest {
    Health(HealthRequest),
    ValidateBundle(ValidateBundleRequest),
    CheckLinks(CheckLinksRequest),
    CreateBundle(authoring::CreateBundleRequest),
    CreatePage(authoring::CreatePageRequest),
    PopulatePage(authoring::PopulatePageRequest),
    RecordMemory(memory::RecordMemoryRequest),
    RecallMemory(memory::RecallMemoryRequest),
    TransitionMemory(memory::TransitionMemoryRequest),
    BuildProjection(BuildProjectionRequest),
    ListBundles(ListBundlesRequest),
    GetDirectory(GetDirectoryRequest),
    GetConcept(GetConceptRequest),
    SearchConcepts(SearchConceptsRequest),
    GetBacklinks(GetBacklinksRequest),
    GetNeighborhood(GetNeighborhoodRequest),
    GetDiagnostics(GetDiagnosticsRequest),
    GetRecentChanges(GetRecentChangesRequest),
    BuildSite(BuildSiteRequest),
    RenderSite(RenderSiteRequest),
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct HealthRequest {}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ValidateBundleRequest {
    pub bundle_root: PathBuf,
    pub profile: ValidationProfile,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct CheckLinksRequest {
    pub bundle_root: PathBuf,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BuildProjectionRequest {
    pub bundle_roots: Vec<PathBuf>,
    pub generated_at: String,
    pub source_revision: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ListBundlesRequest {}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GetDirectoryRequest {
    pub bundle_id: String,
    pub path: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GetConceptRequest {
    pub bundle_id: String,
    pub concept_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SearchConceptsRequest {
    pub text: String,
    pub bundle_id: Option<String>,
    pub concept_type: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_page_size")]
    pub limit: usize,
}

fn default_page_size() -> usize {
    20
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GetBacklinksRequest {
    pub bundle_id: String,
    pub concept_id: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GetNeighborhoodRequest {
    pub bundle_id: String,
    pub concept_id: String,
    #[serde(default = "default_neighborhood_depth")]
    pub depth: usize,
    #[serde(default = "default_page_size")]
    pub limit: usize,
}

fn default_neighborhood_depth() -> usize {
    1
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GetDiagnosticsRequest {
    pub bundle_id: String,
    pub profile: ValidationProfile,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GetRecentChangesRequest {
    pub bundle_id: String,
    pub path: Option<String>,
    #[serde(default = "default_change_limit")]
    pub limit: usize,
}

fn default_change_limit() -> usize {
    50
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RenderSiteRequest {
    #[serde(default)]
    pub bundle_ids: Vec<String>,
    pub output_root: PathBuf,
    #[serde(default)]
    pub base_url: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BuildSiteRequest {
    pub bundle_root: PathBuf,
    pub output_root: PathBuf,
    #[serde(default)]
    pub base_url: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "kind", content = "result", rename_all = "snake_case")]
pub enum WikiOperationResponse {
    Health(HealthResponse),
    Validation(ValidationResponse),
    BundleCreated(authoring::CreateBundleResult),
    PageCreated(authoring::CreatePageResult),
    PagePopulated(authoring::PopulatePageResult),
    MemoryRecorded(memory::MemoryRecord),
    MemoryRecalled(Vec<memory::MemoryRecallResult>),
    MemoryTransitioned(memory::MemoryRecord),
    ProjectionBuilt(ProjectionBuiltResponse),
    Bundles(Vec<BundleSummary>),
    Directory(model::Directory),
    Concept(model::Concept),
    Search(Vec<SearchResult>),
    Backlinks(Vec<model::Link>),
    Neighborhood(NeighborhoodResponse),
    Diagnostics(Vec<Diagnostic>),
    RecentChanges(Vec<model::LogEntry>),
    SiteRendered(SiteRenderedResponse),
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub schema_version: u32,
    pub projection_available: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ValidationResponse {
    pub accepted: bool,
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ProjectionBuiltResponse {
    pub projection: model::WikiProjection,
    pub cache_hit: bool,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct BundleSummary {
    pub id: String,
    pub title: String,
    pub okf_version: String,
    pub concept_count: usize,
    pub directory_count: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct NeighborhoodResponse {
    pub concept_id: String,
    pub outgoing: Vec<model::Link>,
    pub backlinks: Vec<model::Link>,
    pub graph_context: Option<GraphContextSummary>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GraphContextSummary {
    pub status: GraphContextStatus,
    pub items: Vec<GraphContextItem>,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GraphContextStatus {
    Available,
    Degraded,
    Disabled,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct GraphContextItem {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub path: Option<String>,
    pub summary: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SiteRenderedResponse {
    pub route_count: usize,
    pub asset_count: usize,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct WikiApiError {
    pub code: String,
    pub message: String,
    pub details: Option<Value>,
    pub retryable: bool,
}
