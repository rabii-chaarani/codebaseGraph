mod create;
mod edges;
mod nodes;
mod semantic;
mod traversal;

use super::RelationAllowlist;
use crate::syntax_materializer::{GraphEdgeRow, GraphNodeRow};
use std::collections::{BTreeMap, HashMap};

pub(in crate::syntax_materializer) struct Owner {
    pub(in crate::syntax_materializer) node_id: String,
    pub(in crate::syntax_materializer) table: String,
    pub(in crate::syntax_materializer) qualified_name: String,
    pub(in crate::syntax_materializer) scope_id: String,
}

pub(in crate::syntax_materializer) struct NativeBuilder {
    pub(in crate::syntax_materializer) path: String,
    pub(in crate::syntax_materializer) language: String,
    pub(in crate::syntax_materializer) grammar_version: Option<String>,
    pub(in crate::syntax_materializer) source_root: String,
    pub(in crate::syntax_materializer) repository_label: String,
    pub(in crate::syntax_materializer) nodes: HashMap<String, GraphNodeRow>,
    pub(in crate::syntax_materializer) edges: HashMap<String, GraphEdgeRow>,
    pub(in crate::syntax_materializer) symbols_by_name: HashMap<String, Vec<String>>,
    pub(in crate::syntax_materializer) relation_allowlist: RelationAllowlist,
}
