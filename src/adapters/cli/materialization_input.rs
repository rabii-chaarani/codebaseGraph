use crate::adapters::cli::format::{materialize_help, plan_help, watch_help};
use crate::api::{MaterializationRequest, OutputFormat};

#[derive(Clone, Debug, Default)]
pub(crate) struct MaterializeOptions {
    pub(in crate::adapters::cli) input: crate::api::MaterializeOptions,
    pub(crate) help: bool,
    pub(crate) json_output: bool,
}
mod flags;
mod limits;
mod parse;
mod paths;
mod selection;
pub(in crate::adapters::cli) fn materialize_like_help(command_name: &str) -> &'static str {
    match command_name {
        "plan" => plan_help(),
        "watch" => watch_help(),
        _ => materialize_help(),
    }
}

pub(in crate::adapters::cli) fn materialize_request(
    options: &MaterializeOptions,
    output_format: OutputFormat,
) -> MaterializationRequest {
    options.input.to_request(output_format)
}

#[cfg(test)]
mod tests;
