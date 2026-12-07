use crate::storage::maintenance::collection::backup::effects::admission::PreparedMutation;
use crate::storage::maintenance::collection::backup::preparation::outcome::boxed_effect;
use crate::storage::maintenance::collection::backup::{
    BackupAction, File, FixedControlError, FixedFileStamp, MemoryBox, RootedDirectory,
};

use super::{Outcome, Request};

#[allow(clippy::too_many_arguments)]
pub(super) fn cleanup(
    request: &Request<'_>,
    admission: PreparedMutation,
    restored: FixedFileStamp,
    source: RootedDirectory,
    receipt: Option<File>,
    scratch: [u8; 4096],
) -> Outcome {
    let scratch = MemoryBox::new(scratch, request.memory).map_err(FixedControlError::Resource)?;
    let action = BackupAction::CleanupSource(
        crate::storage::maintenance::collection::backup::effects::cleanup::Cleanup {
            admission,
            restored,
            source,
            receipt,
            scratch,
        },
    );
    boxed_effect(action, request.memory)
}
