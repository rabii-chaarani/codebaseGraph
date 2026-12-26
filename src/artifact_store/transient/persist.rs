use super::*;
use crate::artifact_store::envelope::{
    partition_payload_sha256, write_envelope, ARTIFACT_IO_BUFFER_BYTES,
};
use crate::storage::{locks, maintenance::lifecycle::controls::WorkspaceControlFile};
use std::io::{BufWriter, Write};
impl TransientPartition {
    pub(super) fn persist(
        &mut self,
        mut output: WorkspaceControlFile,
        partition: &GraphPartition,
    ) -> Result<(), NativeError> {
        let digest = partition_payload_sha256(partition)?;
        {
            let mut writer = BufWriter::with_capacity(ARTIFACT_IO_BUFFER_BYTES, &mut output);
            write_envelope(&mut writer, &self.key, &digest, partition)?;
            writer.flush()?;
        }
        if let WorkspaceControlFile::Plain(fresh) = &output {
            self.stamp = Some(
                locks::FixedFileStamp::capture(fresh.file(), locks::FixedControlKind::File)
                    .map_err(|_| {
                        NativeError::InvalidInput("transient_artifact_creator_changed".into())
                    })?,
            );
        }
        output.finish_created_recorded()?;
        let file = self.open_created()?;
        self.stamp = Some(
            locks::FixedFileStamp::capture(&file, locks::FixedControlKind::File).map_err(|_| {
                NativeError::InvalidInput("transient_artifact_creator_changed".into())
            })?,
        );
        Ok(())
    }
}
