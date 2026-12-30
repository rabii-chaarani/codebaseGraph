use super::*;

pub(super) fn assemble(
    acc: &mut StagingAccumulator,
    nodes: Tables,
    edges: Tables,
    connectors: (Vec<String>, usize),
) -> StagingResult {
    let (connector_copy_statements, connector_rows) = connectors;
    let mut inputs = nodes.inputs;
    inputs.extend(edges.inputs);
    let mut copy_statements = nodes.statements;
    copy_statements.extend(edges.statements);
    copy_statements.extend(connector_copy_statements);
    let (spill_bytes, high_water_bytes) = acc.metrics.snapshot();
    StagingResult {
        inputs,
        copy_calls: copy_statements.len(),
        copy_statements,
        node_rows: nodes.rows,
        edge_rows: edges.rows,
        connector_rows,
        unique_node_count: nodes.unique,
        unique_edge_count: edges.unique,
        spill_bytes,
        high_water_bytes,
        _legacy_staging: acc.legacy_staging.take(),
    }
}
