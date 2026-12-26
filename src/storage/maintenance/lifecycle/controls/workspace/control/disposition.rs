use crate::storage::maintenance::lifecycle::controls::ControlFailure;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum WorkspaceDisposition {
    None = 0,
    PublishedConsumed = 1,
    AbortedNotPublished = 2,
}

pub(super) fn decode(value: u8) -> Result<WorkspaceDisposition, ControlFailure> {
    match value {
        0 => Ok(WorkspaceDisposition::None),
        1 => Ok(WorkspaceDisposition::PublishedConsumed),
        2 => Ok(WorkspaceDisposition::AbortedNotPublished),
        _ => Err(ControlFailure::Version),
    }
}
