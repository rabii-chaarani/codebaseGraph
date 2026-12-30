//! Syntax operations share one validation and execution path across transports.
use super::*;
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
mod catalog;
mod read;
mod validate;
pub(crate) use catalog::descriptors;
pub use catalog::syntax_fingerprint;
type Result<T> = std::result::Result<T, ApiError>;

/// Temporary staging switch while the installation writer is still v5.
pub fn syntax_v6() -> bool {
    std::env::var_os("CODEBASE_GRAPH_AST_V6").as_deref() == Some(std::ffi::OsStr::new("1"))
}
pub(crate) fn handles(id: &str) -> bool {
    syntax_v6()
        && !matches!(
            id,
            "setup"
                | "reinstall"
                | "uninstall"
                | "refresh"
                | "mcp-install"
                | "materialize"
                | "plan"
        )
}
fn invalid(reason: impl std::fmt::Display) -> ApiError {
    ApiError::new("invalid_syntax_request", reason.to_string())
}
fn string<'a>(args: &'a Value, key: &str) -> Result<&'a str> {
    args[key]
        .as_str()
        .ok_or_else(|| invalid(format!("missing {key}")))
}
fn repo(selector: &RepoSelector) -> Result<PathBuf> {
    if selector.db_path.is_some() || selector.manifest_path.is_some() {
        return Err(invalid(
            "syntax operations require a repository or configuration, not database overrides",
        ));
    }
    context::bind_repo_selector(selector)
        .map_err(invalid)?
        .repo_root
        .ok_or_else(|| invalid("missing repository"))
}
pub(crate) fn execute(id: &str, inv: &OperationInvocation) -> Result<OperationResponse> {
    let args = &inv.arguments;
    validate::request(id, args)?;
    cancel::check().map_err(invalid)?;
    let payload = match id {
        "schema" | "syntax" | "query-helpers" => catalog::catalog(id, args)?,
        _ => read::run(id, args, &repo(&inv.repo)?)?,
    };
    cancel::check().map_err(invalid)?;
    Ok(present(id, inv.output_format, payload))
}
fn present(id: &str, format: OutputFormat, payload: Value) -> OperationResponse {
    let payload = match format {
        OutputFormat::Typed => payload,
        OutputFormat::Block => json!({"text":format!("{id}\n{payload:#}\n"),"structured":payload}),
    };
    OperationResponse::from_payload(id, format, payload)
}
