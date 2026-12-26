use crate::storage::maintenance::collection::backup::{
    FixedControlError, PreparedCanonical, PreparedPrivateMetadata,
};

use super::{control, handles, Bound, Request};

pub(in super::super) fn open(
    request: &Request<'_>,
    ready: &PreparedCanonical,
    metadata: &PreparedPrivateMetadata,
) -> Result<Bound, FixedControlError> {
    let control = control::read(request, ready, metadata)?;
    let address = control.backup_address()?;
    let (root, shard) = handles::directories(request, &control, &address)?;
    let (database, manifest) = handles::source_pair(request, &control)?;
    Ok(Bound {
        control,
        address,
        root,
        shard,
        database,
        manifest,
    })
}
