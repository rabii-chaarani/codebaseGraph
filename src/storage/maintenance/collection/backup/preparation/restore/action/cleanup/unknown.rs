use crate::storage::maintenance::collection::backup::{
    control_work, MemoryBox, PreparedPrivateMetadata, RestoreControl,
};

use super::{Outcome, Request};

pub(super) fn retain(
    request: &Request<'_>,
    metadata: MemoryBox<PreparedPrivateMetadata>,
    control: &RestoreControl,
) -> Outcome {
    let mut work = control_work(metadata, &control.cursor, request.memory, request.cancel)?;
    work.unknown = true;
    Ok(Some(work))
}
