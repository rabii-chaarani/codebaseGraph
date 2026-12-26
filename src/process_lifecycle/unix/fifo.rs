use super::*;
pub(super) fn open(d: &mut BuildDescriptorV2) -> Result<(File, File), String> {
    let path = d.lifecycle_dir.join("writers.fifo");
    let fifo = create(&path)?;
    let metadata = fifo.metadata().map_err(err)?;
    d.proof = ContainmentProof::UnixFifo {
        path: path.clone(),
        device: metadata.dev(),
        inode: metadata.ino(),
    };
    let writer = OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
        .open(&path)
        .map_err(err)?;
    Ok((fifo, writer))
}
fn create(path: &Path) -> Result<File, String> {
    // The covered creator pins the genuinely new FIFO before any child
    // can inherit it. Linux does not support user xattrs on FIFOs; the
    // private hardlink preserves its identity until terminal disposal.
    let created =
        crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedFifo::create_new(path)
            .map_err(err)?;
    let fifo = if let Some(created) = created {
        let _ =
            crate::storage::maintenance::lifecycle::origin::record_created_workspace_fifo(&created);
        created.file().try_clone().map_err(err)?
    } else {
        private_fifo::fallback(path)?
    };
    Ok(fifo)
}
