//! Request-local semantic reads. Locations refer to the leased syntax generation.
use crate::api::{NamedNode, SyntaxHit, SyntaxNodeId, SyntaxSnapshot};
use crate::error::NativeError;
use serde::Serialize;

type Result<T> = std::result::Result<T, NativeError>;

#[derive(Clone, Copy)]
pub enum SemanticTarget<'a> {
    Byte { path: &'a str, byte: usize },
    Node(&'a SyntaxNodeId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ResolutionStatus {
    Resolved,
    Ambiguous,
    Unresolved,
    Unsupported,
    Incomplete,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Resolution {
    pub status: ResolutionStatus,
    pub definition: Option<SyntaxHit>,
    pub evidence: Option<&'static str>,
    pub files_examined: usize,
    pub complete: bool,
}

impl Resolution {
    fn missing(status: ResolutionStatus) -> Self {
        Self {
            status,
            definition: None,
            evidence: None,
            files_examined: 1,
            complete: false,
        }
    }
}

/// Resolve one indexed lexical binding, independent of runtime initialization.
pub fn resolve_symbol(snapshot: &SyntaxSnapshot, target: SemanticTarget<'_>) -> Result<Resolution> {
    let mut budget = Budget::new();
    check_cancel()?;
    let file = File::open(snapshot, target.path())?;
    let index = file.select(target)?;
    let result = file.lookup(snapshot, index, &mut budget)?;
    check_cancel()?;
    Ok(result)
}

mod anchor;
mod binding;
mod budget;
mod eligibility;
mod export;
mod imports;
mod lookup;
mod module;
mod python;
mod scan;
mod scope;
#[cfg(test)]
mod tests;
use anchor::File;
use budget::{check_cancel, Budget};
use ResolutionStatus::*;
impl<'a> SemanticTarget<'a> {
    pub(super) fn path(self) -> &'a str {
        match self {
            Self::Byte { path, .. } => path,
            Self::Node(id) => &id.path,
        }
    }
}
