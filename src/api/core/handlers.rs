use crate::api::context::RepoRuntime;
use crate::api::contracts::{ApiError, OperationRequest, OperationResponse, OutputFormat};
mod errors;
use errors::*;
mod read;
pub(super) use read::*;
mod materialize;
pub(super) use materialize::*;
mod catalog;
pub(super) use catalog::*;
mod setup;
pub(super) use setup::*;
mod remove;
pub(super) use remove::*;
mod install;
pub(super) use install::*;
#[cfg(test)]
#[test]
fn handler_missing_runtime_has_stable_code() {
    let e = errors::required_runtime("search", None).unwrap_err();
    assert_eq!(e.code, "runtime_resolution_failed");
}
