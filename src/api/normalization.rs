mod mcp;
use crate::api::contracts::{
    ApiError, MaterializationRequest, McpInstallRequest, OperationRequest, RefreshRequest,
    RepositoryLifecycleRequest,
};
use crate::api::lifecycle::{expand_path, supported_mcp_clients};
use crate::api::materialization::MaterializeOptions;
use mcp::validate_mcp_install;
const DEFAULT_MATERIALIZATION_MODE: &str = "changed";

mod defaults;
pub(crate) use defaults::normalize_request;
pub(crate) fn normalize_materialize_options(options: &mut MaterializeOptions) {
    default_string(&mut options.mode, DEFAULT_MATERIALIZATION_MODE);
    normalize_paths(&mut options.candidate_paths);
}

mod validate;
pub(crate) use validate::validate_request;
pub(crate) fn required_fields(operation_id: &str) -> &'static [&'static str] {
    match operation_id {
        "query" => &["language", "query"],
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
