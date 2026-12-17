//! Local implementation of the transport-neutral wiki API.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::Mutex,
};

use crate::{
    api::*,
    authoring::*,
    bundle::{discover_bundles, BundleEntryKind, LoadedBundle},
    compiler::*,
    conformance::*,
    diagnostic::DiagnosticSeverity,
    memory::*,
    model::WikiProjection,
    render::{RenderContext, RenderOptions, Renderer},
    search::{SearchIndex, SearchQuery},
    WIKI_SCHEMA_VERSION,
};

pub trait AuthoringOperations: Send + Sync {
    fn create_bundle(
        &self,
        request: CreateBundleRequest,
    ) -> Result<CreateBundleResult, AuthoringError>;
    fn create_page(&self, request: CreatePageRequest) -> Result<CreatePageResult, AuthoringError>;
    fn populate_page(
        &self,
        request: PopulatePageRequest,
    ) -> Result<PopulatePageResult, AuthoringError>;
}

impl<V, R> AuthoringOperations for AuthoringService<V, R>
where
    V: AuthoringValidator + Send + Sync,
    R: RefreshNotifier + Send + Sync,
{
    fn create_bundle(
        &self,
        request: CreateBundleRequest,
    ) -> Result<CreateBundleResult, AuthoringError> {
        AuthoringService::create_bundle(self, request)
    }

    fn create_page(&self, request: CreatePageRequest) -> Result<CreatePageResult, AuthoringError> {
        AuthoringService::create_page(self, request)
    }

    fn populate_page(
        &self,
        request: PopulatePageRequest,
    ) -> Result<PopulatePageResult, AuthoringError> {
        AuthoringService::populate_page(self, request)
    }
}

pub struct LocalWikiService {
    bundle_roots: Vec<PathBuf>,
    projection: Mutex<Option<CachedProjection>>,
    authoring: Option<Box<dyn AuthoringOperations>>,
}

struct CachedProjection {
    sources: Vec<LoadedBundle>,
    projection: WikiProjection,
}

impl LocalWikiService {
    pub fn new(bundle_roots: Vec<PathBuf>) -> Self {
        Self {
            bundle_roots,
            projection: Mutex::new(None),
            authoring: None,
        }
    }

    pub fn with_authoring(mut self, authoring: impl AuthoringOperations + 'static) -> Self {
        self.authoring = Some(Box::new(authoring));
        self
    }

    pub fn into_api(self) -> OkfWikiApi<Self> {
        OkfWikiApi::new(self)
    }

    fn authoring(&self) -> Result<&dyn AuthoringOperations, WikiApiError> {
        self.authoring.as_deref().ok_or_else(|| {
            WikiApiError::new(
                "invalid_request",
                "controlled authoring is not configured for this wiki",
            )
        })
    }
}
impl WikiOperationExecutor for LocalWikiService {
    fn execute(
        &self,
        request: &WikiOperationRequest,
    ) -> Result<WikiOperationResponse, WikiApiError> {
        match request {
            WikiOperationRequest::Health(_) => {
                let current = self.projection();
                let projection_available = self
                    .projection
                    .lock()
                    .map(|projection| projection.is_some())
                    .unwrap_or(false);
                Ok(WikiOperationResponse::Health(HealthResponse {
                    ok: current.as_ref().is_ok_and(|projection| {
                        projection
                            .bundles
                            .iter()
                            .flat_map(|bundle| &bundle.diagnostics)
                            .all(|diagnostic| diagnostic.severity != DiagnosticSeverity::Error)
                    }),
                    schema_version: WIKI_SCHEMA_VERSION,
                    projection_available,
                }))
            }
            WikiOperationRequest::ValidateBundle(request) => {
                let bundle_root = self.configured_bundle_root(&request.bundle_root)?;
                let mut projection = self.compile(&[bundle_root], "runtime", None)?;
                let diagnostics = projection.bundles.remove(0).diagnostics;
                Ok(WikiOperationResponse::Validation(ValidationResponse {
                    accepted: accepts_diagnostics(
                        validation_profile(request.profile),
                        &diagnostics,
                    ),
                    diagnostics,
                }))
            }
            WikiOperationRequest::CheckLinks(request) => {
                let bundle_root = self.configured_bundle_root(&request.bundle_root)?;
                let mut projection = self.compile(&[bundle_root], "runtime", None)?;
                Ok(WikiOperationResponse::Diagnostics(
                    projection.bundles.remove(0).diagnostics,
                ))
            }
            WikiOperationRequest::CreateBundle(request) => {
                let result = self
                    .authoring()?
                    .create_bundle(request.clone())
                    .map_err(authoring_error)?;
                Ok(WikiOperationResponse::BundleCreated(result))
            }
            WikiOperationRequest::CreatePage(request) => {
                let result = self
                    .authoring()?
                    .create_page(request.clone())
                    .map_err(authoring_error)?;
                Ok(WikiOperationResponse::PageCreated(result))
            }
            WikiOperationRequest::PopulatePage(request) => {
                let result = self
                    .authoring()?
                    .populate_page(request.clone())
                    .map_err(authoring_error)?;
                Ok(WikiOperationResponse::PagePopulated(result))
            }
            WikiOperationRequest::RecordMemory(request) => Ok(
                WikiOperationResponse::MemoryRecorded(self.record_memory(request)?),
            ),
            WikiOperationRequest::RecallMemory(request) => Ok(
                WikiOperationResponse::MemoryRecalled(self.recall_memory(request)?),
            ),
            WikiOperationRequest::TransitionMemory(request) => Ok(
                WikiOperationResponse::MemoryTransitioned(self.transition_memory(request)?),
            ),
            WikiOperationRequest::BuildProjection(request) => {
                let roots = if request.bundle_roots.is_empty() {
                    &self.bundle_roots
                } else {
                    &request.bundle_roots
                };
                let mut current = self.projection.lock().map_err(|_| {
                    WikiApiError::new("build_in_progress", "wiki state is unavailable")
                })?;
                let loaded = Self::load(roots)?;
                let projection = Self::compile_loaded(
                    &loaded,
                    &request.generated_at,
                    request.source_revision.clone(),
                );
                let cache_hit = current.as_ref().is_some_and(|cached| {
                    cached.sources == loaded && cached.projection == projection
                });
                let mut configured_roots = self
                    .bundle_roots
                    .iter()
                    .map(|root| root.canonicalize())
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap_or_default();
                configured_roots.sort();
                let mut loaded_roots = loaded
                    .iter()
                    .map(|bundle| bundle.root_path.clone())
                    .collect::<Vec<_>>();
                loaded_roots.sort();
                // Permissive builds may expose partial content and diagnostics,
                // but must not replace the configured service's last good cache.
                if configured_roots == loaded_roots && Self::ensure_acquired(&loaded).is_ok() {
                    *current = Some(CachedProjection {
                        sources: loaded,
                        projection: projection.clone(),
                    });
                }
                Ok(WikiOperationResponse::ProjectionBuilt(
                    ProjectionBuiltResponse {
                        projection,
                        cache_hit,
                    },
                ))
            }
            WikiOperationRequest::ListBundles(_) => {
                let projection = self.projection()?;
                Ok(WikiOperationResponse::Bundles(
                    projection.bundles.iter().map(BundleSummary::from).collect(),
                ))
            }
            WikiOperationRequest::GetDirectory(request) => {
                let projection = self.projection()?;
                let directory = projection
                    .bundles
                    .iter()
                    .find(|bundle| bundle.id == request.bundle_id)
                    .and_then(|bundle| {
                        bundle
                            .directories
                            .iter()
                            .find(|directory| directory.path == request.path)
                    })
                    .cloned()
                    .ok_or_else(|| {
                        WikiApiError::new("concept_not_found", "directory was not found")
                    })?;
                Ok(WikiOperationResponse::Directory(directory))
            }
            WikiOperationRequest::GetConcept(request) => {
                let projection = self.projection()?;
                let concept = find_concept(&projection, &request.bundle_id, &request.concept_id)?;
                Ok(WikiOperationResponse::Concept(concept.clone()))
            }
            WikiOperationRequest::SearchConcepts(request) => {
                let projection = self.projection()?;
                let index = SearchIndex::build(&projection);
                let query = SearchQuery {
                    text: request.text.clone(),
                    bundle: request.bundle_id.clone(),
                    concept_type: request.concept_type.clone(),
                    tags: request.tags.clone(),
                    limit: request.limit.min(100),
                };
                Ok(WikiOperationResponse::Search(index.search(&query)))
            }
            WikiOperationRequest::GetBacklinks(request) => {
                let projection = self.projection()?;
                let concept = find_concept(&projection, &request.bundle_id, &request.concept_id)?;
                Ok(WikiOperationResponse::Backlinks(concept.backlinks.clone()))
            }
            WikiOperationRequest::GetNeighborhood(request) => {
                let projection = self.projection()?;
                let concept = find_concept(&projection, &request.bundle_id, &request.concept_id)?;
                let limit = request.limit.clamp(1, 100);
                Ok(WikiOperationResponse::Neighborhood(NeighborhoodResponse {
                    concept_id: concept.id.clone(),
                    outgoing: concept.outbound_links.iter().take(limit).cloned().collect(),
                    backlinks: concept.backlinks.iter().take(limit).cloned().collect(),
                    graph_context: Some(crate::api::GraphContextSummary {
                        status: GraphContextStatus::Disabled,
                        items: Vec::new(),
                    }),
                }))
            }
            WikiOperationRequest::GetDiagnostics(request) => {
                let loaded = self
                    .load_configured()?
                    .into_iter()
                    .find(|bundle| bundle.id == request.bundle_id)
                    .ok_or_else(|| WikiApiError::new("bundle_not_found", "bundle was not found"))?;
                let mut projection = Self::compile_loaded(&[loaded], "runtime", None);
                Ok(WikiOperationResponse::Diagnostics(
                    projection.bundles.remove(0).diagnostics,
                ))
            }
            WikiOperationRequest::GetRecentChanges(request) => {
                let projection = self.projection()?;
                let mut changes = projection
                    .bundles
                    .iter()
                    .find(|bundle| bundle.id == request.bundle_id)
                    .ok_or_else(|| WikiApiError::new("bundle_not_found", "bundle was not found"))?
                    .directories
                    .iter()
                    .filter(|directory| {
                        request
                            .path
                            .as_ref()
                            .map(|path| directory.path == *path)
                            .unwrap_or(directory.path.is_empty())
                    })
                    .flat_map(|directory| directory.log_entries.clone())
                    .collect::<Vec<_>>();
                changes.sort_by(|left, right| right.date.cmp(&left.date));
                changes.truncate(request.limit.clamp(1, 500));
                Ok(WikiOperationResponse::RecentChanges(changes))
            }
            WikiOperationRequest::BuildSite(request) => {
                let bundle_root = self.configured_bundle_root(&request.bundle_root)?;
                let projection =
                    self.compile(std::slice::from_ref(&bundle_root), "runtime", None)?;
                self.render_projection(projection, &request.output_root, &request.base_url)
            }
            WikiOperationRequest::RenderSite(request) => {
                let mut projection = self.projection()?;
                if !request.bundle_ids.is_empty() {
                    projection
                        .bundles
                        .retain(|bundle| request.bundle_ids.contains(&bundle.id));
                    if projection.bundles.is_empty() {
                        return Err(WikiApiError::new(
                            "bundle_not_found",
                            "no requested bundle was found",
                        ));
                    }
                    projection.normalize();
                }
                self.render_projection(projection, &request.output_root, &request.base_url)
            }
        }
    }
}
mod acquisition;
mod load;
mod profiles;
mod render;
mod roots;
mod snapshot;
use profiles::*;
mod source;
use source::*;
mod compile;
mod locations;
use locations::*;
mod errors;
use errors::*;
mod lookup;
use lookup::*;
mod memory_lookup;
use memory_lookup::*;
mod bundle_lookup;
use bundle_lookup::*;
mod identity;
mod record;
use identity::*;
mod memory_page;
use memory_page::*;
mod recall;
mod records;
use records::*;
mod query;
use query::*;
mod memory_search;
use memory_search::*;
mod replacement;
mod transition;
use replacement::*;
mod extensions;
use extensions::*;
mod frontmatter;
mod save_memory;
use frontmatter::*;
#[cfg(test)]
mod tests;
