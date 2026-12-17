use crate::api::{OutputFormat, RepoSelector};
use std::io::Write;
pub(super) fn output_format(is_json: bool) -> OutputFormat {
    if is_json {
        OutputFormat::Typed
    } else {
        OutputFormat::Block
    }
}

pub(super) fn write_api_response<W: Write>(
    stdout: &mut W,
    payload: &serde_json::Value,
    is_json: &bool,
    pretty: bool,
) -> Result<(), String> {
    if *is_json {
        let text = if pretty {
            serde_json::to_string_pretty(payload).map_err(|error| error.to_string())?
        } else {
            serde_json::to_string(payload).map_err(|error| error.to_string())?
        };
        writeln!(stdout, "{text}").map_err(|error| error.to_string())
    } else {
        let text = payload
            .get("text")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| "block response did not contain text".to_string())?;
        write!(stdout, "{text}").map_err(|error| error.to_string())
    }
}

pub(super) fn repo_selector_from_options(
    repo_root: Option<std::path::PathBuf>,
    config_path: Option<std::path::PathBuf>,
    db_path: Option<std::path::PathBuf>,
    manifest_path: Option<std::path::PathBuf>,
) -> RepoSelector {
    RepoSelector {
        repo_root,
        config_path,
        db_path,
        manifest_path,
    }
}
pub(super) fn write_metadata(
    stdout: &mut impl Write,
    payload: &serde_json::Value,
    options: &super::super::graph::MetadataOutputOptions,
) -> Result<(), String> {
    write_api_response(stdout, payload, &options.format.eq("json"), options.pretty)
}
