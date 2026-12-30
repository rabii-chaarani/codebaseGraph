pub(super) mod prefix;

use super::super::{
    creation::write_synced, frame::image::WorkspaceFrame, frame::image::FRAME_BYTES as FRAME,
};
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn append(
    receipt: &mut WorkspaceOriginFile<'_>,
    bound: &WorkspaceFrame,
    complete: &WorkspaceFrame,
) -> Result<(), NativeError> {
    if !prefix::already_complete(receipt, bound, complete)? {
        receipt.seek(SeekFrom::Start(FRAME as u64))?;
        write_synced(receipt, complete)?;
    }
    receipt.seek(SeekFrom::Start(FRAME as u64))?;
    let mut read = [0; FRAME];
    receipt.read_exact(&mut read)?;
    if &read != complete || receipt.len()? != 2 * FRAME as u64 {
        return Err(NativeError::InvalidInput(
            "workspace_completion_origin_readback_changed".into(),
        ));
    }
    Ok(())
}
