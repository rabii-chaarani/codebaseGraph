use crate::error::NativeError;
use crate::storage::atomic::{create_new_file, sync_dir};
use crate::storage::layout::generation::GenerationPaths;
use std::io::Write;

pub(super) fn write_prepared_marker(paths: &GenerationPaths) -> Result<(), NativeError> {
    let mut ready = create_new_file(&paths.ready_path())?;
    ready.write_all(b"prepared\n")?;
    ready.sync_all()?;
    sync_dir(paths.root())
}
