use crate::adapters::{
    cli::format::mcp_help,
    mcp::{serve_mcp_http, serve_mcp_stdio, McpHttpOptions, McpServeOptions},
};
use crate::daemon_service::{serve_mcp_daemon, McpDaemonOptions};
use std::io;

pub(super) fn serve(args: &[String]) -> Option<Result<(), String>> {
    match args.get(1).map(String::as_str) {
        Some("start") => Some(
            McpServeOptions::parse(&args[2..], mcp_help()).and_then(|options| {
                serve_mcp_stdio(&options, io::stdin().lock(), &mut io::stdout())
            }),
        ),
        Some("http") => Some(
            McpHttpOptions::parse(&args[2..], mcp_help())
                .and_then(|options| serve_mcp_http(&options)),
        ),
        Some("daemon") if args.get(2).map(String::as_str) == Some("serve") => {
            Some(McpDaemonOptions::parse(&args[3..]).and_then(|options| serve_mcp_daemon(&options)))
        }
        _ => None,
    }
}
