use super::*;
use crate::storage::maintenance::lifecycle::controls::JsonInput;
use crate::storage::maintenance::lifecycle::origin::record_completed_workspace_output;

impl StagingOutputFile {
    fn finish(self) -> Option<JsonInput> {
        let Self::Tracked(output) = self else {
            return None;
        };
        let completed = (*output).finish().ok()?;
        // Receipt failure keeps the primary result but forbids early retirement.
        record_completed_workspace_output(&completed).ok()?;
        Some(JsonInput::from_completed(&completed))
    }
}
pub(in crate::staging_writer) fn finish_output(
    writer: BufWriter<StagingOutputFile>,
) -> Result<(), NativeError> {
    finish_tracked(writer).map(drop)
}

pub(in crate::staging_writer) fn finish_tracked(
    mut writer: BufWriter<StagingOutputFile>,
) -> Result<Option<JsonInput>, NativeError> {
    writer.flush()?;
    let output = writer.into_inner().map_err(|error| error.into_error())?;
    Ok(output.finish())
}
