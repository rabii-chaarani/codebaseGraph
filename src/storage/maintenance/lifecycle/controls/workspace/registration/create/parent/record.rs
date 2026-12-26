use super::{NativeError, ParentRunScope};
use crate::storage::locks::{file_identity, FileIdentity, RootedDirectory};
use crate::storage::maintenance::lifecycle::controls::WorkspaceParentRecord;

pub(in super::super) fn write(
    root: &RootedDirectory,
    parent: Option<&ParentRunScope>,
) -> Result<Option<FileIdentity>, NativeError> {
    let Some(parent) = parent else {
        return Ok(None);
    };
    let registration = parent.registration();
    let descriptor = WorkspaceParentRecord {
        root: registration.startup.root.clone(),
        scope: registration.startup.scope,
        scope_file: registration.startup.scope_file,
    };
    let mut file = root.create_new(b".workspace.parent.json")?;
    serde_json::to_writer(&mut file, &descriptor)?;
    file.sync_all()?;
    Ok(Some(file_identity(&file)?))
}
