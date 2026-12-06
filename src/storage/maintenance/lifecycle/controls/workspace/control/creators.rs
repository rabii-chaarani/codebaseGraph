use crate::storage::locks::FileIdentity;
use crate::storage::maintenance::lifecycle::controls::ControlFailure;

mod populated;
mod write;

const CREATOR_BYTES: usize = 120;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super::super) struct WorkspaceMetadataCreator {
    pub(in super::super::super) identity: FileIdentity,
    pub(in super::super::super) operation: [u8; 32],
    pub(in super::super::super) len: u64,
    pub(in super::super::super) digest: [u8; 32],
    pub(in super::super::super) receipt: Option<FileIdentity>,
}

pub(super) fn encode(bytes: &mut [u8], creators: [Option<WorkspaceMetadataCreator>; 3]) {
    for (entry, creator) in bytes.chunks_exact_mut(CREATOR_BYTES).zip(creators) {
        if let Some(creator) = creator {
            write::creator(entry, creator);
        }
    }
}

pub(super) fn decode(
    bytes: &[u8],
) -> Result<[Option<WorkspaceMetadataCreator>; 3], ControlFailure> {
    let mut creators = [None; 3];
    for (out, entry) in creators.iter_mut().zip(bytes.chunks_exact(CREATOR_BYTES)) {
        if entry[0] == 0 {
            if entry.iter().any(|byte| *byte != 0) {
                return Err(ControlFailure::Version);
            }
        } else {
            *out = Some(populated::read(entry)?);
        }
    }
    Ok(creators)
}
