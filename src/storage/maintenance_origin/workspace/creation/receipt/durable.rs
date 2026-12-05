use super::super::super::super::super::maintenance_controls::WorkspaceOriginFile;
use super::super::super::frame::image::WorkspaceFrame;
use std::io::{self, Write};

pub(in crate::storage::maintenance_origin::workspace) fn write_synced(
    receipt: &mut WorkspaceOriginFile<'_>,
    frame: &WorkspaceFrame,
) -> io::Result<()> {
    receipt.write_all(frame)?;
    receipt.sync_all()?;
    receipt.sync_parent()
}
