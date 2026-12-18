use crate::adapters::{
    cli::format::mcp_help,
    mcp::{serve_mcp_stdio, McpServeOptions},
};

pub(super) fn serve(args: &[String]) -> Option<Result<(), String>> {
    match args.get(1).map(String::as_str) {
        Some("start") => {
            Some(McpServeOptions::parse(&args[2..], mcp_help()).and_then(serve_mcp_stdio))
        }
        _ => None,
    }
}
