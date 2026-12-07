use super::{directory, FixedControlError, TerminalBarrierDirectory};
use crate::storage::locks::{FixedControlScratch, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::terminal_invalid;
use std::path::Path;

mod check;

pub(super) use check::verify;

pub(super) fn capture(
    path: &Path,
    scratch: &mut FixedControlScratch,
) -> Result<TerminalBarrierDirectory, FixedControlError> {
    let parent = path.parent().ok_or_else(terminal_invalid)?;
    let basename = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(terminal_invalid)?
        .as_bytes();
    if basename.is_empty() || basename.len() > 255 {
        return Err(terminal_invalid());
    }
    let pin = directory::open(parent, scratch)?;
    let identity = directory::identity(&pin)?;
    let directory = RootedDirectory::open_readonly_root(parent, identity)?;
    verify(&directory, basename)?;
    let mut name = [0; 255];
    name[..basename.len()].copy_from_slice(basename);
    Ok(TerminalBarrierDirectory::Absent {
        parent: parent.to_owned(),
        identity,
        name,
        name_len: basename.len() as u8,
        _pin: pin,
    })
}
