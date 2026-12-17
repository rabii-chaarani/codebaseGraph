use super::*;

use crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile;
pub(super) fn bind(fresh: FreshLifecycleFile, path: &Path) -> WorkspaceControlFile {
    let file = crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile::from_created(
        fresh, path,
    );
    if let Some(tracked) = file.tracking() {
        let _ = crate::storage::maintenance::lifecycle::origin::record_created_workspace_control(
            tracked,
        );
    }
    file
}
pub(super) fn stream(
    file: &mut WorkspaceControlFile,
    value: &impl Serialize,
) -> Result<(), String> {
    let mut writer = BufWriter::new(file);
    serde_json::to_writer(&mut writer, value).map_err(err)?;
    writer.flush().map_err(err)
}
