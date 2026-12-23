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
}
