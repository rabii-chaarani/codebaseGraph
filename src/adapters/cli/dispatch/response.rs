use crate::api::OutputFormat;
use std::io::Write;
pub(super) fn output_format(is_json: bool) -> OutputFormat {
    if is_json {
        OutputFormat::Typed
    } else {
        OutputFormat::Block
    }
}

pub(super) use super::super::output::write_api_response;

pub(super) fn write_metadata(
    stdout: &mut impl Write,
    payload: &serde_json::Value,
    options: &super::super::graph::MetadataOutputOptions,
) -> Result<(), String> {
    write_api_response(stdout, payload, options.format == "json", options.pretty)
}
