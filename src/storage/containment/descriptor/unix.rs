mod eof;

use crate::storage::containment::{BuildDescriptorV2, ContainmentProof};
use std::fs::OpenOptions;
use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};

pub(crate) fn probe_descriptor(d: &BuildDescriptorV2) -> Result<bool, String> {
    let ContainmentProof::UnixFifo {
        path,
        device,
        inode,
    } = &d.proof
    else {
        return Ok(false);
    };
    let fifo = match OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(path)
    {
        Ok(f) => f,
        Err(_) => return Ok(false),
    };
    let m = fifo.metadata().map_err(|e| e.to_string())?;
    if !m.file_type().is_fifo() || m.dev() != *device || m.ino() != *inode {
        return Ok(false);
    }
    eof::fifo_is_empty(fifo)
}
