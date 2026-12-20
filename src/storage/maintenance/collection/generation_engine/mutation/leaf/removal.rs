use crate::storage::locks::{FixedControlError, FixedFileStamp};
use crate::storage::maintenance::lifecycle::generations::leaf::mutation::GenerationMutation;

pub(super) fn unlink(
    mutation: &GenerationMutation<'_>,
    tombstone: &[u8; 73],
    stamp: &FixedFileStamp,
) -> Result<(), FixedControlError> {
    let root = mutation.managed_root();
    stamp.recheck(&root.open_readonly_file(tombstone)?)?;
    root.unlink_file(tombstone, mutation.leaf().payload)?;
    root.sync_namespace().map_err(Into::into)
}

pub(super) fn detach(
    mutation: &GenerationMutation<'_>,
    tombstone: &[u8; 73],
    stamp: &FixedFileStamp,
) -> Result<(), FixedControlError> {
    let leaf = mutation.leaf();
    let root = mutation.managed_root();
    let source = mutation.source_parent();
    stamp.recheck(&source.open_readonly_file(leaf.name())?)?;
    source.rename_no_replace(
        leaf.name(),
        root,
        tombstone,
        leaf.payload,
        crate::storage::locks::FixedControlKind::File,
    )?;
    source.sync_namespace()?;
    root.sync_namespace().map_err(Into::into)
}
