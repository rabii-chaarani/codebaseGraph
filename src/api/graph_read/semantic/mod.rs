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
    let mut request = Request::new(snapshot, 2);
    let Some(file) = request.load(target.path())? else {
        return Ok(Resolution::missing(Incomplete));
    };
    let index = file.select(target)?;
    let mut result = file.lookup(index, &mut request)?;
    result.files_examined = request.examined;
    check_cancel()?;
    Ok(result)
}

mod caller;
mod candidates;
mod coverage;
mod discovery;
mod documents;
mod impact;
mod incoming;
mod inspect;
mod request;
mod reverse;
mod scope_filter;
mod verify;
use request::Request;
pub(crate) use reverse::reverse;
mod body;
mod calls;
mod edges;
mod function;
mod outgoing;
mod visit;
mod web;
pub(crate) use calls::calls;
mod anchor;
mod binding;
mod budget;
mod declarations;
mod eligibility;
mod export;
mod imports;
mod lexical;
mod lookup;
mod module;
mod module_path;
mod procedures;
mod python;
mod rust;
mod rust_import;
mod rust_proof;
mod rust_scope;
mod scan;
mod scope;
mod sibling;
mod systems;
#[cfg(test)]
mod tests;
mod typescript;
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

mod lex_scan;
mod public_function;
mod simple;
mod ts_export;
mod ts_path;

mod external_mod;
