use super::*;

pub(super) fn write(
    file: fs::File,
    request: &LadybugWritePhaseRequest,
) -> Result<bool, NativeError> {
    let mut writer = BufWriter::new(file);
    serde_json::to_writer(&mut writer, request)?;
    writer.flush()?;
    Ok(true)
}
pub(super) fn fallback(path: &Path, request: &LadybugWritePhaseRequest) -> Result<(), NativeError> {
    // Optional activation may have created an unattested empty
    // inode. Primary request construction remains available.
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    write(file, request).map(|_| ())
}
pub(super) fn record(
    output: crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile,
    request: &LadybugWritePhaseRequest,
) -> Result<(), NativeError> {
    let _ =
        crate::storage::maintenance::lifecycle::origin::record_created_workspace_output(&output);
    let mut writer = BufWriter::new(output);
    serde_json::to_writer(&mut writer, request)?;
    writer.flush()?;
    let output = writer
        .into_inner()
        .map_err(|error| NativeError::Io(error.into_error()))?;
    if let Ok(completed) = output.finish() {
        let _ = crate::storage::maintenance::lifecycle::origin::record_completed_workspace_output(
            &completed,
        );
    }
    Ok(())
}
