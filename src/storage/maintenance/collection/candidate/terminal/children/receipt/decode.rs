use super::super::super::super::{locks, FixedControlKind, FixedFileStamp};
use super::{CleanupMemory, RootedDirectory};
use crate::storage::maintenance::lifecycle::origin::{
    decode_workspace_output_origin, WorkspaceOriginFacts,
};

pub(super) fn facts(
    registry: &RootedDirectory,
    name: &[u8],
    memory: &CleanupMemory,
) -> Option<WorkspaceOriginFacts> {
    let file = registry.open_readonly_file(name).ok()?;
    let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).ok()?;
    let mut bytes = [0; 1024];
    locks::read_fixed_range(&file, 0, &mut bytes).ok()?;
    decode_workspace_output_origin(&bytes, stamp.identity(), None, memory).ok()
}
