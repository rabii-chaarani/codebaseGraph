#[path = "catalog_support.rs"]
pub(crate) mod support;

pub(crate) use self::support::schema_statements_from_copy_statements;
use self::support::{
    filter_architecture_group, metadata_payload, ARCHITECTURE_QUERIES_JSON, GRAPH_SCHEMA_JSON,
    QUERY_HELPERS_JSON,
};
use crate::parser::grammar_node_types;
use crate::profiles::built_in_profiles;
use crate::protocol::LanguageProfile;
use serde_json::{json, Value};

mod nodes;
mod syntax;
use nodes::*;
mod filter;
pub use filter::filter_catalog;
pub(crate) use syntax::supported_syntax_languages;
use syntax::{syntax_catalog, unsupported_syntax_language};
pub fn load_catalog(kind: &str) -> Result<Value, String> {
    let source = match kind {
        "schema" => GRAPH_SCHEMA_JSON,
        "query-helpers" => QUERY_HELPERS_JSON,
        "architecture-queries" => ARCHITECTURE_QUERIES_JSON,
        "syntax" => return Ok(json!({"languages": supported_syntax_languages()})),
        _ => return Err(format!("unknown catalog kind: {kind}")),
    };
    metadata_payload(source)
        .map_err(|error| format!("failed to parse embedded catalog {kind}: {error}"))
}

#[cfg(test)]
mod tests;
