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

type OperationResult = Result<WikiOperationResponse, WikiApiError>;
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
mod browse;
mod build;
mod checks;
mod diagnostics;
mod dispatch;
mod health;
mod history;
mod links;
mod local;
mod memories;
mod search;
mod site;
#[cfg(test)]
mod tests;
mod writes;
