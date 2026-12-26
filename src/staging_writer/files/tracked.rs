use super::*;
impl StagingOutputFile {
    pub(in crate::staging_writer) fn create(path: &Path) -> Result<Self, NativeError> {
        match crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile::create_new(
            path,
        ) {
            Ok(Some(output)) => {
                let _ =
                    crate::storage::maintenance::lifecycle::origin::record_created_workspace_output(
                        &output,
                    );
                Ok(Self::Tracked(Box::new(output)))
            }
            Ok(None) | Err(_) => Ok(Self::Plain(File::create(path)?)),
        }
    }
    fn finish(self) {
        if let Self::Tracked(output) = self {
            if let Ok(completed) = (*output).finish() {
                // Keep the actual completed-output guards through receipt
                // publication. Failure preserves the primary staging result;
                // the unproven output remains ineligible for collection.
                let _ = crate::storage::maintenance::lifecycle::origin::record_completed_workspace_output(
                    &completed,
                );
            }
        }
    }
}
pub(in crate::staging_writer) fn finish_output(
    mut writer: BufWriter<StagingOutputFile>,
) -> Result<(), NativeError> {
    writer.flush()?;
    let output = writer.into_inner().map_err(|error| error.into_error())?;
    output.finish();
    Ok(())
}
