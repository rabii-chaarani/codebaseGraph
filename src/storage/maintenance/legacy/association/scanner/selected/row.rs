use crate::storage::maintenance::collection::json::JsonToken;
use crate::storage::maintenance::legacy::association::cache::projection::Rows;
use crate::storage::maintenance::legacy::association::{LegacyIssue, Scanner};

mod classification;
mod context;
mod fields;
mod project;
mod witness;

pub(super) use context::Scope;

pub(super) fn project(
    scanner: &mut Scanner<'_>,
    token: JsonToken,
    scope: &Scope<'_>,
    rows: &mut Rows<'_>,
) -> Result<(), LegacyIssue> {
    let fields = fields::read(scanner, token, scope.edge)?;
    let facts = context::Facts {
        bytes: scanner.source,
        memory: scanner.memory,
        fields,
        scope,
    };
    let Some((domain, identity)) = classification::read(&facts)? else {
        return Ok(());
    };
    if let Some(projected) = project::fields(&facts, domain, identity)? {
        witness::emit(scope, rows, domain, projected)?;
    }
    Ok(())
}
