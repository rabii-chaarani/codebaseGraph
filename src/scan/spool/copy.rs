use super::{fs, Path};
use crate::hash;
use crate::storage::maintenance::lifecycle::controls::WorkspaceControlFile;
mod stream;
use stream::copy_and_hash;

pub(in crate::scan) fn copy_snapshot(
    source: &Path,
    temporary: &Path,
    final_path: &Path,
) -> std::io::Result<(u64, Option<WorkspaceControlFile>, String)> {
    use crate::process_lifecycle::FreshLifecycleFile;

    // Only the actual exclusive creator may bind this temporary inode and its
    // intended publication name. Existing caller-owned paths are not adopted.
    if let Ok(fresh) = FreshLifecycleFile::create(temporary) {
        let mut output = WorkspaceControlFile::from_created(fresh, final_path);
        if let Some(tracked) = output.tracking() {
            let _ =
                crate::storage::maintenance::lifecycle::origin::record_created_workspace_control(
                    tracked,
                );
        }
        let (length, copied_hash) = copy_and_hash(&mut fs::File::open(source)?, &mut output)?;
        return Ok((length, Some(output), copied_hash));
    }
    let length = fs::copy(source, temporary)?;
    Ok((length, None, hash::sha256_file(temporary)?))
}
