## Stdio compatibility check

The seven AST tools in `tools.json` were captured with `tools/list` over stdio for CBG-TREE-01 D09.
The graph_resolve entry adds the CBG-SEM-01 A4a contract alongside those schemas.
Run `cargo test --locked --lib mcp_stdio_serves_tools_and_tool_errors`
to compare the SDK response to the full catalog, including input schemas.

For an independent client check, install a temporary repository containing
a Python function named `calculate_invoice_total`. Launch the server with
`mcp start --repo-root PATH --refresh-policy off`, initialize, list tools,
and exercise each tool. Verify that a write query returns a tool error
and the session still answers a ping.
The graph_calls entry covers CBG-SEM-01 A4b.
The graph_references entry and incoming calls cover CBG-SEM-01 A5.

The catalog includes graph_impact for scoped reverse call traversal.
