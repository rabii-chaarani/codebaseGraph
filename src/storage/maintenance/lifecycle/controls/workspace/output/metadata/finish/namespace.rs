use super::{io, Path, WorkspaceCreatedControl};
use crate::storage::locks::{file_identity, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::invalid_control_io;

pub(super) fn verify(
    control: &WorkspaceCreatedControl,
    destination: Option<&Path>,
) -> io::Result<RootedDirectory> {
    let source = control.fresh.path();
    let target = destination.unwrap_or(source);
    if target.parent() != source.parent()
        || target.file_name().map(|name| name.as_encoded_bytes()) != Some(control.intended_name())
    {
        return Err(invalid_control_io());
    }
    control
        .scope
        .revalidate()
        .map_err(|_| invalid_control_io())?;
    let parent_path = source.parent().ok_or_else(invalid_control_io)?;
    let parent = RootedDirectory::open_readonly_root(parent_path, control.binding.parent)?;
    let source_name = &control.binding.name[..usize::from(control.binding.name_len)];
    let file = parent.open_metadata_file(source_name)?;
    if file_identity(&file).map_err(|_| invalid_control_io())? != control.binding.output {
        return Err(invalid_control_io());
    }
    Ok(parent)
}
