mod catalog;
mod commands;
mod context;
mod exit;
mod graph_commands;
mod health;
mod query;
mod response;
mod search;
use super::format::top_level_help;
pub use exit::error_exit_code;
use std::io::Write;
pub fn run<I, S, W>(args: I, stdout: &mut W) -> Result<(), String>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
    W: Write,
{
    let args: Vec<String> = args.into_iter().map(Into::into).collect();
    match args.split_first() {
        Some((command, rest)) if !matches!(command.as_str(), "-h" | "--help") => {
            commands::run(command, rest, stdout)
        }
        _ => writeln!(stdout, "{}", top_level_help()).map_err(|error| error.to_string()),
    }
}
use crate::api::{CodebaseGraphApi, OperationRequest, OperationResponse};
fn execute_api_request(request: OperationRequest) -> Result<OperationResponse, String> {
    CodebaseGraphApi::new()
        .execute_operation(&request)
        .map_err(|error| error.message)
}
#[cfg(test)]
#[test]
fn blank_context_query_is_omitted() {
    assert_eq!(context::optional_query("   ".into()), None);
    assert_eq!(
        context::optional_query(" term ".into()).as_deref(),
        Some(" term ")
    );
}
