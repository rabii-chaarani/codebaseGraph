//! Syntax operations share one validation and execution path across transports.
use super::*;
use serde_json::{json, Value};
use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};
mod catalog;
mod read;
pub(crate) use read::{checked_store, store};
mod validate;
pub(crate) use catalog::descriptors;
pub use catalog::syntax_fingerprint;
type Result<T> = std::result::Result<T, ApiError>;

/// Only isolated legacy regression controls explicitly select v5 through D09.
pub fn syntax_v6() -> bool {
    std::env::var_os("CODEBASE_GRAPH_AST_V6").as_deref() != Some(std::ffi::OsStr::new("0"))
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
pub(crate) fn check_selector(selector: &RepoSelector) -> Result<()> {
    if selector.db_path.is_some() || selector.manifest_path.is_some() {
        return Err(invalid(
            "syntax operations require a repository or configuration, not database overrides",
        ));
    }
    Ok(())
}
fn repo(selector: &RepoSelector) -> Result<PathBuf> {
    context::bind_repo_selector(selector)
        .map_err(invalid)?
        .repo_root
        .ok_or_else(|| invalid("missing repository"))
}
pub(crate) fn execute(id: &str, inv: &OperationInvocation) -> Result<OperationResponse> {
    check_selector(&inv.repo)?;
    validate::request(id, &inv.arguments)?;
    graph_read::session::watch::syntax(|| dispatch(id, inv))
}
fn dispatch(id: &str, inv: &OperationInvocation) -> Result<OperationResponse> {
    let args = &inv.arguments;

    cancel::check().map_err(invalid)?;
    let payload = match id {
        "schema" | "syntax" | "query-helpers" => catalog::catalog(id, args)?,
        _ => read::run(id, args, &repo(&inv.repo)?)?,
    };
    cancel::check().map_err(invalid)?;
    present(id, inv.output_format, payload)
}

// Allow an escaped block copy plus coordinator metadata within the 16 MiB frame.
const MAX_RESPONSE: usize = 4 << 20;
fn present(id: &str, format: OutputFormat, payload: Value) -> Result<OperationResponse> {
    let mut bytes = Vec::new();
    let mut writer = Bounded(&mut bytes);
    serde_json::to_writer(&mut writer, &payload).map_err(|_| {
        ApiError::new(
            "response_too_large",
            "syntax result exceeds 4 MiB, narrow the request",
        )
    })?;
    let payload = match format {
        OutputFormat::Typed => payload,
        OutputFormat::Block => {
            let text = String::from_utf8(bytes).map_err(invalid)?;
            json!({"text":format!("{id}\n{text}\n"),"structured":payload})
        }
    };
    Ok(OperationResponse::from_payload(id, format, payload))
}
struct Bounded<'a>(&'a mut Vec<u8>);
impl std::io::Write for Bounded<'_> {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        if data.len() > MAX_RESPONSE - self.0.len() {
            return Err(std::io::ErrorKind::FileTooLarge.into());
        }
        self.0.extend_from_slice(data);
        Ok(data.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[test]
fn bounded_even_when_block_text_needs_escaping() {
    let text = "\\".repeat(MAX_RESPONSE / 2 - 1);
    let result = present("query", OutputFormat::Block, json!(text)).unwrap();
    assert!(serde_json::to_vec(&result).unwrap().len() < 16 << 20);
    for format in [OutputFormat::Typed, OutputFormat::Block] {
        let err = present("query", format, json!(format!("{text}x"))).unwrap_err();
        assert_eq!(err.code, "response_too_large");
    }
}
