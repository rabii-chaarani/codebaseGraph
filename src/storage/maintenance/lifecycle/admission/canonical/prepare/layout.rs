use crate::storage::maintenance::lifecycle::admission::{
    invalid, AdmissionError, BoundConfiguration, PathBuf, Problem, ReferenceDomain,
};

mod direct;
mod managed;
mod target;

pub(super) use target::binding;

pub(super) struct Layout {
    pub(super) worker: PathBuf,
    pub(super) state_lock: Option<PathBuf>,
    pub(super) workspaces: WorkspacePaths,
}

pub(super) struct WorkspacePaths {
    pub(super) workers: PathBuf,
    pub(super) phases: PathBuf,
    pub(super) state: PathBuf,
    pub(super) direct: bool,
}

pub(super) fn resolve(
    binding: &BoundConfiguration,
    expected: &ReferenceDomain,
) -> Result<Layout, AdmissionError> {
    let (domain, layout) = match &binding.direct {
        Some(pair) => direct::paths(pair)?,
        None => managed::paths(&binding.storage)?,
    };
    if !domain.same_scope(expected) {
        return Err(invalid(Problem::Changed));
    }
    Ok(layout)
}
