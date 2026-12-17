use super::super::{
    format::graph::*,
    graph::{ArchitectureQueryOptions, MetadataOutputOptions, SyntaxCatalogOptions},
};
use super::execute_api_request;
use super::response::*;
use crate::api::OperationRequest;
use std::io::Write;
pub(super) fn schema(args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    run(
        MetadataOutputOptions::parse(args, "schema")?,
        "schema",
        None,
        graph_schema_help(),
        stdout,
    )
}
pub(super) fn helpers(args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    run(
        MetadataOutputOptions::parse(args, "query-helpers")?,
        "query-helpers",
        None,
        graph_query_helpers_help(),
        stdout,
    )
}
pub(super) fn architecture(args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    let options = ArchitectureQueryOptions::parse(args)?;
    run(
        options.output,
        "architecture-queries",
        options.group,
        graph_architecture_queries_help(),
        stdout,
    )
}
pub(super) fn syntax(args: &[String], stdout: &mut impl Write) -> Result<(), String> {
    let options = SyntaxCatalogOptions::parse(args)?;
    run(
        options.output,
        "syntax",
        Some(options.language),
        graph_syntax_help(),
        stdout,
    )
}
mod output;
use output::run;
