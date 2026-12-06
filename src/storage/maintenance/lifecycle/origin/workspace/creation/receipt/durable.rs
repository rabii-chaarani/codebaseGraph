use super::super::super::frame::image::WorkspaceFrame;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginFile;
use std::io::{self, Write};

pub(in crate::storage::maintenance::lifecycle::origin::workspace) fn write_synced(
    receipt: &mut WorkspaceOriginFile<'_>,
    frame: &WorkspaceFrame,
) -> io::Result<()> {
    receipt.write_all(frame)?;
    receipt.sync_all()?;
    receipt.sync_parent()
}
