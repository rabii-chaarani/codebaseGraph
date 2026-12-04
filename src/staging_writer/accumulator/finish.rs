use super::output::{ConnectorSink, JsonTableSink};
use super::records::{
    ConnectorRecord, EdgeIdentity, EndpointRequest, EndpointSide, MergedEdge, RawRecord,
    ResolvedEndpoint, ResolvedNodeType,
};
use super::StagingAccumulator;
use crate::error::NativeError;
use crate::staging_writer::files::create_staging_directory;
use crate::staging_writer::merge::{merge_edge_value, merge_node_value};
use crate::staging_writer::result::StagingResult;
use crate::staging_writer::rows::{EdgeStagedRow, NodeStagedRow};
use crate::staging_writer::spill::{
    RecordFileReader, RecordFileWriter, SortedSpool, SortedStream, SpillRecord,
};
use std::fs;

impl StagingAccumulator {
    pub(crate) fn finish(mut self) -> Result<StagingResult, NativeError> {
        if let Some(error) = self.pending_error.take() {
            return Err(error);
        }
        create_staging_directory(&self.staging_dir)?;
        let raw_records = self.raw_records.take().ok_or_else(|| {
            NativeError::InvalidInput("staging record spool was not initialized".to_string())
        })?;
        let mut raw_stream = raw_records.finish()?;
        let run_root = self.run_workspace.path();
        let merged_edges_path = run_root.join("merged-edges.bin");
        let node_types_path = run_root.join("node-types.bin");
        let mut merged_edges = RecordFileWriter::create(&merged_edges_path, self.metrics.clone())?;
        let mut node_types = RecordFileWriter::create(&node_types_path, self.metrics.clone())?;
        let mut endpoints = SortedSpool::new(
            run_root,
            "endpoints",
            self.chunk_limit,
            self.metrics.clone(),
        )?;
        let mut nodes = JsonTableSink::new(
            &self.staging_dir,
            self.output_chunk_limit,
            self.metrics.clone(),
        );

        let unique_node_count = merge_staged_rows(
            &mut raw_stream,
            &mut nodes,
            &mut merged_edges,
            &mut node_types,
            &mut endpoints,
        )?;
        let (node_copy_statements, node_rows) = nodes.finish()?;
        merged_edges.finish()?;
        node_types.finish()?;

        let mut endpoint_stream = endpoints.finish()?;
        let mut node_type_reader = RecordFileReader::<ResolvedNodeType>::open(&node_types_path)?;
        let mut current_node_type = node_type_reader.next()?;
        let mut resolved_endpoints = SortedSpool::new(
            run_root,
            "resolved-endpoints",
            self.chunk_limit,
            self.metrics.clone(),
        )?;
        while let Some(endpoint) = endpoint_stream.next()? {
            while current_node_type
                .as_ref()
                .is_some_and(|node_type| node_type.id < endpoint.node_id)
            {
                current_node_type = node_type_reader.next()?;
            }
            let node_type = current_node_type
                .as_ref()
                .filter(|node_type| node_type.id == endpoint.node_id)
                .ok_or_else(|| endpoint.missing_error())?;
            resolved_endpoints.push(&ResolvedEndpoint {
                relation: endpoint.relation,
                edge_id: endpoint.edge_id,
                side: endpoint.side,
                node_type: node_type.table.clone(),
            })?;
        }
        drop(node_type_reader);
        fs::remove_file(&node_types_path)?;

        let mut resolved_stream = resolved_endpoints.finish()?;
        let mut merged_edge_reader = RecordFileReader::<MergedEdge>::open(&merged_edges_path)?;
        let mut edges = JsonTableSink::new(
            &self.staging_dir,
            self.output_chunk_limit,
            self.metrics.clone(),
        );
        let mut connectors = SortedSpool::new(
            run_root,
            "connectors",
            self.chunk_limit,
            self.metrics.clone(),
        )?;
        let mut accepted_edge_ids = SortedSpool::new(
            run_root,
            "accepted-edge-ids",
            self.chunk_limit,
            self.metrics.clone(),
        )?;
        self.write_edges(
            &mut merged_edge_reader,
            &mut resolved_stream,
            &mut edges,
            &mut accepted_edge_ids,
            &mut connectors,
        )?;
        drop(merged_edge_reader);
        fs::remove_file(&merged_edges_path)?;
        let (edge_copy_statements, edge_rows) = edges.finish()?;
        let mut accepted_edge_stream = accepted_edge_ids.finish()?;
        let mut previous_edge_id = None;
        let mut unique_edge_count = 0_usize;
        while let Some(edge) = accepted_edge_stream.next()? {
            if previous_edge_id.as_ref() == Some(&edge.id) {
                continue;
            }
            unique_edge_count = unique_edge_count.checked_add(1).ok_or_else(|| {
                NativeError::InvalidInput("unique edge count overflow".to_string())
            })?;
            previous_edge_id = Some(edge.id);
        }

        let mut connector_sink = ConnectorSink::new(
            &self.staging_dir,
            self.output_chunk_limit,
            self.metrics.clone(),
        );
        let mut connector_stream = connectors.finish()?;
        let mut previous_connector_key = None;
        while let Some(connector) = connector_stream.next()? {
            let key = connector.sort_key();
            if previous_connector_key.as_ref() == Some(&key) {
                continue;
            }
            connector_sink.push(&connector)?;
            previous_connector_key = Some(key);
        }
        let (connector_copy_statements, connector_rows) = connector_sink.finish()?;

        let mut copy_statements = node_copy_statements;
        copy_statements.extend(edge_copy_statements);
        copy_statements.extend(connector_copy_statements);
        let (spill_bytes, high_water_bytes) = self.metrics.snapshot();
        Ok(StagingResult {
            copy_calls: copy_statements.len(),
            copy_statements,
            node_rows,
            edge_rows,
            connector_rows,
            unique_node_count,
            unique_edge_count,
            spill_bytes,
            high_water_bytes,
            _legacy_staging: self.legacy_staging.take(),
        })
    }

    fn write_edges(
        &self,
        merged_edge_reader: &mut RecordFileReader<MergedEdge>,
        resolved_stream: &mut SortedStream<ResolvedEndpoint>,
        edges: &mut JsonTableSink,
        accepted_edge_ids: &mut SortedSpool<EdgeIdentity>,
        connectors: &mut SortedSpool<ConnectorRecord>,
    ) -> Result<(), NativeError> {
        while let Some(edge) = merged_edge_reader.next()? {
            let source = take_resolved_endpoint(
                resolved_stream,
                &edge.table,
                &edge.id,
                EndpointSide::Source,
            )?;
            let target = take_resolved_endpoint(
                resolved_stream,
                &edge.table,
                &edge.id,
                EndpointSide::Target,
            )?;
            if !self
                .relation_constraints
                .allows(&edge.table, &source.node_type, &target.node_type)
            {
                continue;
            }
            edges.push(&edge.table, &edge.row)?;
            accepted_edge_ids.push(&EdgeIdentity {
                id: edge.id.clone(),
            })?;
            connectors.push(&ConnectorRecord {
                relation: edge.table.clone(),
                side: EndpointSide::Source,
                from_type: source.node_type,
                to_type: edge.table.clone(),
                from_id: edge.row.source_id.clone(),
                to_id: edge.id.clone(),
                role: "source".to_string(),
            })?;
            connectors.push(&ConnectorRecord {
                relation: edge.table.clone(),
                side: EndpointSide::Target,
                from_type: edge.table.clone(),
                to_type: target.node_type,
                from_id: edge.id,
                to_id: edge.row.target_id.clone(),
                role: "target".to_string(),
            })?;
        }
        Ok(())
    }
}

fn merge_staged_rows(
    raw_stream: &mut SortedStream<RawRecord>,
    nodes: &mut JsonTableSink,
    merged_edges: &mut RecordFileWriter<MergedEdge>,
    node_types: &mut RecordFileWriter<ResolvedNodeType>,
    endpoints: &mut SortedSpool<EndpointRequest>,
) -> Result<usize, NativeError> {
    let mut node_group: Option<(String, String, NodeStagedRow)> = None;
    let mut edge_group: Option<(String, String, EdgeStagedRow)> = None;
    let mut type_group: Option<(String, String)> = None;
    let mut unique_node_count = 0_usize;
    while let Some(record) = raw_stream.next()? {
        match record {
            RawRecord::Node { table, id, row, .. } => {
                if let Some((current_table, current_id, current_row)) = node_group.as_mut() {
                    if *current_table == table && *current_id == id {
                        merge_node_value(current_row, row);
                        continue;
                    }
                }
                if let Some((table, _, row)) = node_group.take() {
                    nodes.push(&table, &row)?;
                }
                node_group = Some((table, id, row));
            }
            RawRecord::Edge { table, id, row, .. } => {
                if let Some((table, _, row)) = node_group.take() {
                    nodes.push(&table, &row)?;
                }
                if let Some((current_table, current_id, current_row)) = edge_group.as_mut() {
                    if *current_table == table && *current_id == id {
                        merge_edge_value(current_row, row);
                        continue;
                    }
                }
                if let Some((table, id, row)) = edge_group.take() {
                    write_merged_edge(merged_edges, endpoints, table, id, row)?;
                }
                edge_group = Some((table, id, row));
            }
            RawRecord::NodeType { id, table, .. } => {
                if let Some((table, id, row)) = edge_group.take() {
                    write_merged_edge(merged_edges, endpoints, table, id, row)?;
                }
                if type_group
                    .as_ref()
                    .is_some_and(|(current_id, _)| *current_id == id)
                {
                    continue;
                }
                if let Some((id, table)) = type_group.take() {
                    node_types.push(&ResolvedNodeType { id, table })?;
                    unique_node_count = unique_node_count.checked_add(1).ok_or_else(|| {
                        NativeError::InvalidInput("unique node count overflow".to_string())
                    })?;
                }
                type_group = Some((id, table));
            }
        }
    }
    if let Some((table, _, row)) = node_group.take() {
        nodes.push(&table, &row)?;
    }
    if let Some((table, id, row)) = edge_group.take() {
        write_merged_edge(merged_edges, endpoints, table, id, row)?;
    }
    if let Some((id, table)) = type_group.take() {
        node_types.push(&ResolvedNodeType { id, table })?;
        unique_node_count = unique_node_count
            .checked_add(1)
            .ok_or_else(|| NativeError::InvalidInput("unique node count overflow".to_string()))?;
    }
    Ok(unique_node_count)
}

fn write_merged_edge(
    writer: &mut RecordFileWriter<MergedEdge>,
    endpoints: &mut SortedSpool<EndpointRequest>,
    table: String,
    id: String,
    row: EdgeStagedRow,
) -> Result<(), NativeError> {
    endpoints.push(&EndpointRequest {
        node_id: row.source_id.clone(),
        relation: table.clone(),
        edge_id: id.clone(),
        side: EndpointSide::Source,
    })?;
    endpoints.push(&EndpointRequest {
        node_id: row.target_id.clone(),
        relation: table.clone(),
        edge_id: id.clone(),
        side: EndpointSide::Target,
    })?;
    writer.push(&MergedEdge { table, id, row })
}

fn take_resolved_endpoint(
    stream: &mut SortedStream<ResolvedEndpoint>,
    relation: &str,
    edge_id: &str,
    side: EndpointSide,
) -> Result<ResolvedEndpoint, NativeError> {
    let endpoint = stream.next()?.ok_or_else(|| {
        NativeError::InvalidInput(format!(
            "edge {edge_id} is missing its {} endpoint resolution",
            side.as_str()
        ))
    })?;
    if endpoint.relation != relation || endpoint.edge_id != edge_id || endpoint.side != side {
        return Err(NativeError::InvalidInput(format!(
            "edge {edge_id} has inconsistent {} endpoint resolution",
            side.as_str()
        )));
    }
    Ok(endpoint)
}
