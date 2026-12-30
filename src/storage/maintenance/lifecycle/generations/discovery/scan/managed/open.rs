use super::super::failure::WalkError;
use super::GenerationReport;
use crate::{
    error::NativeError,
    storage::{
        layout::managed::current::read_current,
        locks::{path_identity, FixedFileStamp, RootedDirectory},
    },
};
use std::path::Path;

pub(super) fn root(path: &Path) -> Result<RootedDirectory, WalkError> {
    RootedDirectory::open_readonly_root(path, path_identity(path).map_err(WalkError::Observation)?)
        .map_err(WalkError::from)
}

pub(super) struct Scan {
    pub(super) generation: [u8; 128],
    pub(super) generation_len: u8,
    pub(super) current: FixedFileStamp,
    pub(super) generations: RootedDirectory,
}

pub(super) fn scan(root: &RootedDirectory) -> Result<Option<Scan>, WalkError> {
    let current = match read_current(root) {
        Err(NativeError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        result => result.map_err(WalkError::Observation)?,
    };
    let generations = root.open_directory_readonly(b"generations")?;
    Ok(Some(Scan {
        generation: current.0,
        generation_len: current.1,
        current: current.2,
        generations,
    }))
}

// Syntax-only destinations never publish a legacy pointer. Without one,
// retain every residual entry and never emit a candidate, even with FINAL.
pub(super) fn without_current(
    root: &RootedDirectory,
    path: &Path,
    memory: &crate::storage::maintenance::collection::budget::CleanupMemory,
    cancel: &dyn Fn() -> bool,
) -> Result<GenerationReport, WalkError> {
    let generations = root.open_directory_readonly(b"generations")?;
    let mut count = 0_u64;
    let visited = generations.visit_entries(&mut [0; 4096], &mut |_| {
        if cancel() {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        count = count.saturating_add(1);
        Ok(())
    });
    if cancel() {
        return Err(WalkError::Cancelled);
    }
    visited?;
    let verified =
        count == 1 && super::super::super::super::syntax_retirement::verified_prior(path, memory);
    let unknown = count - u64::from(verified);
    Ok(observation(count, unknown))
}

fn observation(inspected: u64, unknown: u64) -> GenerationReport {
    GenerationReport {
        inspected,
        unknown,
        #[cfg(test)]
        category_complete: unknown == 0,
        #[cfg(test)]
        active: 0,
        #[cfg(test)]
        final_generations: 0,
    }
}
