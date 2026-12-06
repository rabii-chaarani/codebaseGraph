use super::super::capsule;
use super::{birth, capture, publication, request::Request};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;

pub(super) fn prepare(
    prepared: &mut PreparedLegacyScope,
    request: Option<Request>,
    memory: &CleanupMemory,
) -> Result<(), FixedControlError> {
    let root = capture::refresh(prepared, memory)?;
    let name = prepared.paths.controls[1]
        .file_name()
        .unwrap()
        .as_encoded_bytes();
    let state = root.open_readonly_file(name);
    if prepared.observation.is_some() {
        return publication::prepare(prepared, request.as_ref(), memory);
    }
    let saved = capsule::read(&root, state)?;
    birth::prepare(prepared, &root, saved, request, memory)
}
