use super::*;
use crate::{api::SyntaxNodeId, parser::tree_sitter::pattern::Group, tree_codec::DecodedTree};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    ops::{Range, RangeInclusive},
};

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryIssue {
    Unavailable,
    Changed,
    Incompatible,
    MatchLimit,
}

#[derive(Debug, Default, Serialize)]
pub struct SyntaxQueryResults {
    pub matches: Vec<SyntaxMatch>,
    pub issues: BTreeMap<String, QueryIssue>,
    pub complete: bool,
    pub truncated: bool,
}
#[derive(Debug, Serialize)]
pub struct SyntaxMatch {
    pub path: String,
    pub language: String,
    pub pattern: usize,
    pub bytes: Range<usize>,
    pub captures: Vec<SyntaxCapture>,
}
#[derive(Debug, Serialize)]
pub struct SyntaxCapture {
    pub id: Option<SyntaxNodeId>,
    pub capture: String,
    pub kind: &'static str,
    pub field: Option<&'static str>,
    pub bytes: Range<usize>,
    pub lines: RangeInclusive<usize>,
    pub child_count: usize,
}

impl SyntaxMatch {
    pub(super) fn bind(
        file: IndexedFile<'_>,
        language: &str,
        tree: &DecodedTree,
        group: Group,
    ) -> Result<Self> {
        let mut captures = Vec::new();
        for c in group.captures {
            let id = c
                .ordinal
                .map(|i| bind_id(file, tree, i, c.kind, &c.bytes, c.field))
                .transpose()?;
            captures.push(SyntaxCapture {
                id,
                capture: c.capture,
                kind: c.kind,
                field: c.field,
                bytes: c.bytes,
                lines: c.lines,
                child_count: c.child_count,
            });
        }
        Ok(Self {
            path: file.path.into(),
            language: language.into(),
            pattern: group.pattern,
            bytes: group.bytes,
            captures,
        })
    }
}
fn bind_id(
    file: IndexedFile<'_>,
    tree: &DecodedTree,
    ordinal: usize,
    kind: &str,
    bytes: &Range<usize>,
    field: Option<&str>,
) -> Result<SyntaxNodeId> {
    let valid = tree
        .tree
        .nodes
        .get(ordinal)
        .is_some_and(|n| n.kind == kind && &n.bytes == bytes && n.field == field);
    if !valid {
        return Err(NativeError::InvalidInput(
            "native capture disagrees with indexed tree".into(),
        ));
    }
    Ok(SyntaxNodeId {
        path: file.path.into(),
        tree_key: file.key.into(),
        ordinal,
    })
}
