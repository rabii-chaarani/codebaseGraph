use super::super::super::{frame::image::WorkspaceFrame, frame::image::FRAME_BYTES as FRAME};
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile;
use std::io::{Read, Seek, SeekFrom};

pub(in super::super) fn already_complete(
    receipt: &mut WorkspaceOriginFile<'_>,
    bound: &WorkspaceFrame,
    complete: &WorkspaceFrame,
) -> Result<bool, NativeError> {
    let len = receipt.len()?;
    if !(FRAME as u64..=2 * FRAME as u64).contains(&len) {
        return Err(NativeError::InvalidInput(
            "workspace_origin_unknown_size_preserved".into(),
        ));
    }
    let mut read = [0; 2 * FRAME];
    let image = &mut read[..len as usize];
    receipt.seek(SeekFrom::Start(0))?;
    receipt.read_exact(image)?;
    let (first, prefix) = image.split_at(FRAME);
    if first != bound || prefix != &complete[..prefix.len()] {
        return Err(NativeError::InvalidInput(
            "workspace_origin_unknown_bytes_preserved".into(),
        ));
    }
    Ok(prefix.len() == FRAME)
}
