use super::{create_snapshot_directory, NativeError, Path, PathBuf};
use crate::hash;
mod attempt;
mod publish;

const SOURCE_SNAPSHOT_ATTEMPTS: usize = 3;

pub(in crate::scan) fn spool_stable_source(
    source: &Path,
    snapshot_root: &Path,
    relative: &str,
    expected: &str,
) -> Result<(PathBuf, u64), NativeError> {
    let partition_id = hash::partition_id(relative);
    let shard = snapshot_root.join(&partition_id[..2]);
    create_snapshot_directory(&shard)?;
    let final_path = shard.join(format!("{partition_id}-{expected}.snapshot"));
    let mut failures = attempt::Failures::default();
    for attempt in 0..SOURCE_SNAPSHOT_ATTEMPTS {
        let temporary = temporary_path(&shard, &partition_id, attempt);
        if let Some((length, output)) =
            attempt::copy(&mut failures, source, &temporary, &final_path, expected)
        {
            publish::finish(output, &temporary, &final_path, expected, relative)?;
            return Ok((final_path, length));
        }
        let _ = std::fs::remove_file(temporary);
    }
    Err(attempt::into_error(failures, relative))
}

fn temporary_path(shard: &Path, partition_id: &str, attempt: usize) -> PathBuf {
    shard.join(format!(
        ".{partition_id}.{}.{attempt}.snapshot",
        std::process::id()
    ))
}
