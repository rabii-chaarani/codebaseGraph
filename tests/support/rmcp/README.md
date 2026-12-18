## Stdio compatibility check

In an empty temporary repository, add and stage a Python file containing
`def calculate_invoice_total(quantity, unit_price): return quantity * unit_price`.
Run `codebase-graph install --mcp-client none --agent-hooks none --instructions-target skip --skip-mcp-config`.
From this checkout, use `python3 tests/support/rmcp/contract.py codebase-graph /absolute/path/to/fixture`.
The inventory comes from v4.2.4. Compare repeated runs on the same machine with the same graph.
