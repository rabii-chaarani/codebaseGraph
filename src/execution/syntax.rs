use crate::{
    error::NativeError,
    storage::syntax::{self, SyntaxInput, SyntaxRefresh},
};
use std::path::Path;

/// Take a complete source snapshot under the syntax writer lease.
/// The caller owns source confinement and must supply a stable, existing,
/// dedicated directory with authority to publish. Do not reenter this writer.
pub fn refresh_syntax(
    root: &Path,
    collect: impl FnOnce() -> Result<Vec<SyntaxInput>, NativeError>,
) -> Result<SyntaxRefresh, NativeError> {
    let writer = syntax::Writer::acquire(root)?;
    let mut inputs = collect()?;
    inputs.sort_unstable_by(|a, b| a.path.cmp(&b.path));
    writer.publish(inputs)
}
