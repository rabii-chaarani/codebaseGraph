use super::WORKSPACE_RETIRE_BYTES;
use crate::storage::maintenance::collection::candidate::terminal::output::work::evidence::Retirement;

pub(super) fn write(bytes: &mut [u8; WORKSPACE_RETIRE_BYTES], work: &Retirement) {
    bytes[192..224].copy_from_slice(&work.origin.binding.operation);
    for (offset, id) in [(224, work.scope.root), (240, work.origin.receipt)] {
        let (first, second) = id.fixed_words();
        bytes[offset..offset + 8].copy_from_slice(&first.to_le_bytes());
        bytes[offset + 8..offset + 16].copy_from_slice(&second.to_le_bytes());
    }
    bytes[256] = u8::from(work.origin.directory);
}
