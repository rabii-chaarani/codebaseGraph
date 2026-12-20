mod boundary;

use super::apply;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;

recover_publication!(PreparedLegacyScope, |prepared, plan, grant, owner| {
    let boundary = boundary::open(
        &prepared.location,
        &prepared.paths,
        &mut prepared.captured,
        plan,
        grant,
    )?;
    let scope = apply::Scope {
        root: &boundary.root,
        gate: &boundary.gate,
        paths: &prepared.paths.controls,
    };
    apply::recover(scope, plan, owner, &mut prepared.captured.scratch, grant)
});
