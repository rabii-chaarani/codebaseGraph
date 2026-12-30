pub(crate) mod session;
use crate::api::catalog::support::{metadata_payload, value_array, value_str, GRAPH_SCHEMA_JSON};
use crate::db_writer::{
    connect_ladybug_database, open_ladybug_database, open_ladybug_database_with_config,
    retry_transient_database, READ_RETRY_POLICY,
};
use crate::protocol::SearchBackendMetadata;
use lbug::{Connection, SystemConfig, Value};
use serde_json::json;
use std::{collections::BTreeSet, path::Path};

#[derive(Debug, Clone)]
pub(crate) struct GraphSearchRequest {
    pub(crate) query: String,
    pub(crate) layer: String,
    pub(crate) limit: usize,
    pub(crate) profile: String,
    pub(crate) budget: usize,
    pub(crate) context_limit: usize,
    pub(crate) max_depth: Option<usize>,
    pub(crate) detail: String,
}

mod counts;
pub(crate) use counts::{count_graph_edges, count_graph_nodes};
mod search;
pub(crate) use search::execute_graph_search;
mod fts;
use fts::search_ladybug_fts;

mod sidecar;
use sidecar::search_sidecar;
mod hydrate;
use hydrate::hydrate_sidecar_hit;
mod backend;
mod row;
use backend::*;

mod context;
pub(crate) use context::execute_graph_context;
mod accept;
mod profile;
mod walk;
#[derive(Default)]
struct Traversal {
    context: Vec<serde_json::Value>,
    seen: BTreeSet<String>,
    frontier: std::collections::VecDeque<(String, String, usize)>,
}
mod order;
use order::*;

mod layers;
use layers::*;
mod selection;
use selection::*;
mod relations;
use relations::*;

mod query;
mod results;
pub(crate) use query::execute_read_only_query;
mod validate;
pub(crate) use validate::validate_read_only_statement;
pub(crate) fn cypher_single_quoted(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

fn cypher_identifier(value: &str) -> String {
    value.replace('`', "``")
}

fn span_json(line_start: Option<i64>, line_end: Option<i64>) -> serde_json::Value {
    let mut span = serde_json::Map::new();
    if let Some(line_start) = line_start {
        span.insert("line_start".to_string(), json!(line_start));
    }
    if let Some(line_end) = line_end {
        span.insert("line_end".to_string(), json!(line_end));
    }
    serde_json::Value::Object(span)
}

mod text;
use text::*;
mod coordinate;
use coordinate::*;
mod score;
use score::*;
mod count_value;
use count_value::value_to_u64;
mod integer;
mod json_value;
mod scalar;
use json_value::json_safe_value;
mod keyword;
use keyword::*;
mod parameters;
use parameters::*;
mod binding;
use binding::*;

mod neighbors;
use neighbors::query_relation_neighbors;
mod statement;
mod targets;
use statement::neighbor_statement;
mod evidence;
mod fts_query;
mod neighbor;
use fts_query::*;
#[derive(Debug, Clone)]
struct SearchHitRow {
    id: String,
    node_type: String,
    label: String,
    qualified_name: String,
    path: String,
    line_start: Option<i64>,
    line_end: Option<i64>,
    summary: String,
    grammar_version: String,
    tree_sitter_node_type: String,
    score: f64,
    rank_score: f64,
    index_order: usize,
    layer: String,
}

mod ranking;
use ranking::*;
mod lexical;
use lexical::*;
mod priority;
use priority::*;
pub(crate) mod native;
pub(crate) mod offline;
mod payload;
#[cfg(test)]
mod tests;
