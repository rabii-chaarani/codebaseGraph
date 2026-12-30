mod mcp;
use mcp::validate_mcp_install;
mod lookup;
mod read_defaults;
use crate::api::contracts::{
    ApiError, ContextRequest, HealthRequest, MaterializationRequest, McpInstallRequest,
    OperationInvocation, OperationRequest, QueryRequest, RefreshRequest,
    RepositoryLifecycleRequest, SearchRequest,
};
use crate::api::lifecycle::{expand_path, supported_mcp_clients};
use crate::api::materialization::MaterializeOptions;
use serde_json::json;

pub(crate) const DEFAULT_PROFILE: &str = "brief";
pub(crate) const DEFAULT_LAYER: &str = "semantic";
pub(crate) const DEFAULT_DETAIL: &str = "standard";
pub(crate) const DEFAULT_SEARCH_LIMIT: usize = 3;
pub(crate) const DEFAULT_SEARCH_BUDGET: usize = 600;
pub(crate) const DEFAULT_CONTEXT_LIMIT: usize = 3;
pub(crate) const DEFAULT_QUERY_LIMIT: usize = 100;
const DEFAULT_MATERIALIZATION_MODE: &str = "changed";

mod impact;
mod prepare;
pub(crate) use prepare::prepare_operation_request;
mod arguments;
mod health;
mod read;
use arguments::*;
mod defaults;
pub(crate) use defaults::normalize_request;
pub(crate) fn normalize_materialize_options(options: &mut MaterializeOptions) {
    default_string(&mut options.mode, DEFAULT_MATERIALIZATION_MODE);
    normalize_paths(&mut options.candidate_paths);
}

mod validate;
pub(crate) use validate::validate_request;
mod catalog;
mod checks;
mod layers;
mod query;
use layers::*;

pub(crate) fn required_fields(operation_id: &str) -> &'static [&'static str] {
    if crate::api::syntax_v6() {
        return match operation_id {
            "query" => &["language", "query"],
            "syntax" => &["language"],
            _ => &[],
        };
    }
    match operation_id {
        "search" => &["query"],
        "query" => &["statement"],
        "syntax" => &["language"],
        _ => &[],
    }
}

mod materialize;
use materialize::*;
mod install;
use install::*;
mod hooks;
use hooks::*;

mod fields;
use fields::*;

mod clients;
mod lifecycle;
use lifecycle::*;
mod strings;
use strings::*;

#[cfg(test)]
mod tests;
#[cfg(test)]
#[test]
fn health_confirmation_rejects_numeric_flags() {
    assert!(health::confirm(&json!({"confirm_legacy_quiescence":1})).is_err());
    assert!(!health::confirm(&json!({})).unwrap());
}

#[cfg(test)]
#[test]
fn normalize_paths_trims_sorts_and_deduplicates() {
    let mut paths = vec!["./b".into(), "a".into(), " b ".into(), " ".into()];
    strings::normalize_paths(&mut paths);
    assert_eq!(paths, ["a", "b"]);
}

#[cfg(test)]
#[test]
fn client_shortcuts_are_action_specific() {
    assert!(clients::lifecycle("all", "uninstall").is_ok());
    assert!(clients::lifecycle("none", "setup").is_ok());
}

#[cfg(test)]
#[test]
fn syntax_catalog_requires_explicit_language() {
    assert!(catalog::validate("syntax", None).is_err());
    assert!(catalog::validate("syntax", Some("rust")).is_ok());
}
