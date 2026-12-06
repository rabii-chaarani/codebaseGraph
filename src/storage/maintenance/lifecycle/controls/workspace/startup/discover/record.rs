use super::{File, NativeError, Path, WorkspaceBinding};
use {
    crate::storage::maintenance::lifecycle::controls::read_exact_image,
    crate::storage::maintenance::lifecycle::controls::WORKSPACE_SCOPE_NAME,
};

pub(super) struct Observation {
    pub(super) file: File,
    pub(super) scope: Option<WorkspaceBinding>,
}

pub(super) fn read(root: &Path) -> Result<Option<Observation>, NativeError> {
    let path = root.join(std::str::from_utf8(WORKSPACE_SCOPE_NAME).unwrap());
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let scope = read_exact_image::<512>(&file)
        .ok()
        .and_then(|bytes| WorkspaceBinding::decode(&bytes).ok());
    Ok(Some(Observation { file, scope }))
}
