//! Optional, bounded composition with the public source-graph API.

use std::path::Path;

use serde_json::Value;

use crate::api::{GraphContextItem, GraphContextStatus, GraphContextSummary};

const MAX_RESULTS: usize = 10;
const MAX_SUMMARY_CHARS: usize = 240;

pub trait GraphClient {
    fn search(&self, repository_root: &Path, query: &str, limit: usize) -> Result<Value, String>;

    fn context(
        &self,
        repository_root: &Path,
        node_id: &str,
        node_type: &str,
        limit: usize,
    ) -> Result<Value, String>;
}

#[derive(Clone, Debug)]
pub struct GraphContextAdapter<C> {
    client: Option<C>,
    result_limit: usize,
}

#[cfg(feature = "graph-context")]
#[derive(Debug, Default)]
pub struct PublicGraphClient {
    api: codebase_graph::api::CodebaseGraphApi,
}

mod adapter;
#[cfg(feature = "graph-context")]
mod client;
mod paths;
#[cfg(test)]
mod tests;
mod translation;
