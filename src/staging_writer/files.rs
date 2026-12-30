use crate::error::NativeError;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

mod csv;
mod paths;
mod sink;
mod tracked;
pub(super) use crate::file_names::stage_file_stem;
pub(super) use csv::write_csv_field;
pub(crate) use paths::copy_path;
mod finish;
pub(super) use finish::{finish_output, finish_tracked};
/// Tracking is optional producer metadata. Only the factory's genuine new-file
/// token may produce Origin; ordinary caller-owned or preexisting paths retain
/// their historical File::create behavior without being adopted.
pub(super) enum StagingOutputFile {
    Tracked(Box<crate::storage::maintenance::lifecycle::controls::WorkspaceOutputFile>),
    Plain(File),
}
/// Only an actual exclusive directory-creation token may attest namespace
/// birth. Existing/unregistered paths preserve primary creation behavior.
pub(super) fn create_staging_directory(path: &Path) -> Result<(), NativeError> {
    match crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory::create_new(
        path,
    ) {
        Ok(Some(created)) => {
            let _ =
                crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory(
                    &created,
                );
            Ok(())
        }
        Ok(None) | Err(_) => Ok(std::fs::create_dir_all(path)?),
    }
}
#[cfg(test)]
#[test]
fn stage_names_and_quoted_csv_fields_are_stable() {
    assert_eq!(stage_file_stem("..A-B."), "a_b");
    assert_eq!(stage_file_stem("___"), "table");
    let mut field = Vec::new();
    csv::write_csv_field(&mut field, "a,\"b").unwrap();
    assert_eq!(field, b"\"a,\"\"b\"");
}
