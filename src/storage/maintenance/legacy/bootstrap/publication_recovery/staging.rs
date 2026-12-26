mod boundary;

use super::apply;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyStagingScope;

recover_publication!(
    PreparedLegacyStagingScope,
    |prepared, plan, grant, owner| {
        let scratch = &mut prepared.scratch;
        let paths = (
            prepared.root.as_path(),
            prepared.staging.as_path(),
            prepared.paths[0].as_path(),
        );
        let boundary = boundary::open(paths, (prepared.staging_stamp.identity(), plan), scratch)?;
        let scope = apply::Scope {
            root: &boundary.root,
            gate: &boundary.gate,
            paths: &prepared.paths,
        };
        apply::recover(scope, plan, owner, scratch, grant)
    }
);
