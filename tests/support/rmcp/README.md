## Stdio compatibility check

The eight original entries in `tools.json` were captured from v4.2.4. The ninth tool, `graph_change_impact`, reuses the semantic context contract.
Run `cargo test --locked --lib mcp_stdio_serves_tools_and_tool_errors`
to compare the SDK response to the full catalog, including input schemas.

For an independent client check, install a temporary repository containing
a Python function named `calculate_invoice_total`. Launch the server with
`mcp start --repo-root PATH --refresh-policy off`, initialize, list tools,
and exercise each tool. Verify that a write query returns a tool error
and the session still answers a ping.
