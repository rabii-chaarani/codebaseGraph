use super::StagingAccumulator;
use crate::api::catalog::schema_statements_from_copy_statements;
use crate::db_writer::{write_database, LadybugWriteRequest};
use crate::partition_builder::GraphPartition;
use crate::protocol::ManifestEntry;
use crate::syntax_materializer::{GraphEdgeRow, GraphNodeRow};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

mod encoding;
mod ordering;
mod rows;

fn partition(
    content_hash: &str,
    nodes: Vec<GraphNodeRow>,
    edges: Vec<GraphEdgeRow>,
) -> GraphPartition {
    let node_count = nodes.len();
    let edge_count = edges.len();
    GraphPartition {
        entry: ManifestEntry {
            path: "file.py".to_string(),
            content_hash: content_hash.to_string(),
            language: "python".to_string(),
            partition_id: "partition".to_string(),
            artifact_key: None,
            node_ids: nodes.iter().map(|node| node.id.clone()).collect(),
            edge_ids: edges.iter().map(|edge| edge.id.clone()).collect(),
            node_types: nodes
                .iter()
                .map(|node| (node.id.clone(), node.table.clone()))
                .collect(),
            edge_types: edges
                .iter()
                .map(|edge| (edge.id.clone(), edge.edge_type.clone()))
                .collect(),
            node_count,
            edge_count,
            materialized_at: "now".to_string(),
        },
        nodes,
        edges,
    }
}

fn unique_statement_tables(statements: &[String]) -> Vec<&str> {
    let mut tables = Vec::new();
    for table in statements
        .iter()
        .map(|statement| statement.split(" FROM ").next().unwrap())
    {
        if tables.last().copied() != Some(table) {
            tables.push(table);
        }
    }
    tables
}

fn staged_json_rows(root: &Path) -> BTreeMap<String, Vec<Value>> {
    let mut paths = fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<Vec<_>>();
    paths.sort();
    let mut rows = BTreeMap::<String, Vec<Value>>::new();
    for path in paths {
        let stem = path.file_stem().unwrap().to_string_lossy();
        let table = unchunked_stem(&stem).to_string();
        rows.entry(table)
            .or_default()
            .extend(read_json_array(&path));
    }
    rows
}

fn staged_csv_rows(root: &Path) -> BTreeMap<String, Vec<String>> {
    let mut paths = fs::read_dir(root)
        .unwrap()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "csv"))
        .collect::<Vec<_>>();
    paths.sort();
    let mut rows = BTreeMap::<String, Vec<String>>::new();
    for path in paths {
        let stem = path.file_stem().unwrap().to_string_lossy();
        let table = unchunked_stem(&stem).to_string();
        rows.entry(table).or_default().extend(
            fs::read_to_string(path)
                .unwrap()
                .lines()
                .skip(1)
                .map(str::to_string),
        );
    }
    rows
}

fn unchunked_stem(stem: &str) -> &str {
    stem.rsplit_once("__")
        .filter(|(_, suffix)| suffix.len() == 6 && suffix.bytes().all(|byte| byte.is_ascii_digit()))
        .map_or(stem, |(base, _)| base)
}

fn node(id: &str, table: &str, label: &str) -> GraphNodeRow {
    GraphNodeRow {
        id: id.to_string(),
        table: table.to_string(),
        label: label.to_string(),
        kind: label.to_string(),
        language: "python".to_string(),
        grammar_version: None,
        path: "file.py".to_string(),
        qualified_name: label.to_string(),
        scope_id: String::new(),
        line_start: Some(1),
        line_end: Some(1),
        byte_start: Some(0),
        byte_end: Some(1),
        tree_sitter_node_type: "identifier".to_string(),
        capture_name: "name".to_string(),
        summary: String::new(),
        metadata: json!({}),
    }
}

fn edge(id: &str, edge_type: &str, source_id: &str, target_id: &str) -> GraphEdgeRow {
    GraphEdgeRow {
        id: id.to_string(),
        edge_type: edge_type.to_string(),
        source_id: source_id.to_string(),
        target_id: target_id.to_string(),
        kind: "contains".to_string(),
        confidence: 1.0,
        field_name: None,
        child_index: None,
        line_start: None,
        line_end: None,
        byte_start: None,
        byte_end: None,
        metadata: json!({}),
    }
}

fn temp_staging_dir(name: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("codebase_graph_staging_{name}_{nanos}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn read_json_array(path: &Path) -> Vec<Value> {
    let content = fs::read_to_string(path).unwrap();
    serde_json::from_str(&content).unwrap()
}
