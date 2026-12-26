use super::{FixedControlError, Job};
use crate::storage::locks::{path_identity, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::member::current::read_active;
use {
    crate::storage::maintenance::legacy::generations_engine::invalid,
    crate::storage::maintenance::legacy::generations_engine::managed_runs_empty,
};

pub(super) fn ready(job: &mut Job) -> Result<bool, FixedControlError> {
    let root = RootedDirectory::open_readonly_root(
        &job.storage,
        path_identity(&job.storage).map_err(|_| invalid())?,
    )?;
    let (current, len, stamp) = read_active(&root)?;
    if !managed_runs_empty(&root)? {
        return Ok(false);
    }
    if job.member_name[4..usize::from(job.member_len)] == current[..usize::from(len)] {
        return Err(invalid());
    }
    job.current = Some(stamp);
    Ok(true)
}
