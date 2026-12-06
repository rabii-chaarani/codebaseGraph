use super::{invalid, Entry, File, FixedControlError, FrameFiles, WorkspaceBinding};
use {
    crate::storage::maintenance::lifecycle::controls::read_exact_image,
    crate::storage::maintenance::lifecycle::controls::terminal_invalid,
    crate::storage::maintenance::lifecycle::controls::PublisherBinding,
};

pub(super) fn verify(
    file: &File,
    scope: &WorkspaceBinding,
    files: &FrameFiles,
) -> Result<(), FixedControlError> {
    let binding = PublisherBinding::decode(&read_exact_image::<512>(file)?)
        .map_err(|_| terminal_invalid())?;
    if binding.root != scope.root
        || binding.coordination != scope.owner
        || binding.incarnation != scope.nonce
        || Some(binding.selector) != files.identity(Entry::Selector)
        || binding.data.map(Some) != [files.identity(Entry::Data0), files.identity(Entry::Data1)]
    {
        return Err(invalid("publication_binding"));
    }
    Ok(())
}
