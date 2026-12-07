use crate::error::NativeError;
use crate::storage::locks::{FileIdentity, RootedDirectory};

use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::read::read_final;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::legacy::read_legacy_final;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::read::read_origin;

pub(super) fn require_open(
    directory: &RootedDirectory,
    managed: FileIdentity,
    matches_scope: impl Fn(RootOriginBinding) -> bool,
) -> Result<(), NativeError> {
    if let Ok((origin, image, _)) = read_origin(directory, managed) {
        if matches_scope(origin.scope)
            && read_final(directory, origin.final_source(), &image).is_ok()
        {
            return Err(NativeError::InvalidInput(
                "managed_generation_retired_rebuild_required".into(),
            ));
        }
    }
    if let Ok((closed, _, _)) = read_legacy_final(directory, managed) {
        if matches_scope(closed.scope) {
            return Err(NativeError::InvalidInput(
                "managed_generation_retired_rebuild_required".into(),
            ));
        }
    }
    Ok(())
}
