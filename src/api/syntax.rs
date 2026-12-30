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
pub(crate) fn execute(
    id: &str,
    inv: &OperationInvocation,
    attach_health: impl FnOnce(&mut Value),
) -> Result<OperationResponse> {
    check_selector(&inv.repo)?;
    validate::request(id, &inv.arguments)?;
    graph_read::session::watch::syntax(|| dispatch(id, inv, attach_health))
}
fn dispatch(
    id: &str,
    inv: &OperationInvocation,
    attach_health: impl FnOnce(&mut Value),
) -> Result<OperationResponse> {
    let args = &inv.arguments;

    cancel::check().map_err(invalid)?;
    let mut payload = match id {
        "schema" | "syntax" | "query-helpers" => catalog::catalog(id, args)?,
        _ => read::run(id, args, &repo(&inv.repo)?)?,
    };
    cancel::check().map_err(invalid)?;
    if id == "health" {
        attach_health(&mut payload);
    }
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

#[cfg(test)]
#[test]
fn syntax_blocks_preserve_status_errors_and_truncation() {
    for (operation, payload) in [
        (
            "health",
            json!({"generation":null,"refresh":{"state":"blocked","last_error":"permission denied\nwhile scanning"},"graph_readable":false}),
        ),
        ("context", json!({"nodes":[],"truncated":false})),
        (
            "query",
            json!({"matches":[],"complete":false,"truncated":true}),
        ),
    ] {
        let result = present(operation, OutputFormat::Block, payload.clone()).unwrap();
        assert_eq!(result.payload["structured"], payload);
        let (name, data) = result.payload["text"]
            .as_str()
            .unwrap()
            .split_once('\n')
            .unwrap();
        assert_eq!(name, operation);
        assert_eq!(serde_json::from_str::<Value>(data).unwrap(), payload);
    }
}
