mod durable;

pub(in crate::storage::maintenance::lifecycle::origin::workspace) use durable::write_synced;

use super::super::{facts::WorkspaceOriginFacts, frame::encode, frame::image::FRAME_BYTES};
use crate::error::NativeError;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile;
use std::io::{Read, Seek, SeekFrom};

pub(super) fn write_bound(
    receipt: &mut WorkspaceOriginFile<'_>,
    bound: WorkspaceOriginFacts,
    changed: &'static str,
) -> Result<(), NativeError> {
    let frame = encode(bound);
    write_synced(receipt, &frame)?;
    receipt.seek(SeekFrom::Start(0))?;
    let mut read = [0; FRAME_BYTES];
    receipt.read_exact(&mut read)?;
    if read != frame || receipt.len()? != FRAME_BYTES as u64 {
        return Err(NativeError::InvalidInput(changed.into()));
    }
    Ok(())
}
