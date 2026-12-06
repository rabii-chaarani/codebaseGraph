use crate::process_lifecycle::FreshLifecycleFile;

mod attach;
mod finish;
mod names;
mod tracked;
mod write;

pub(crate) use tracked::{WorkspaceControlPublication, WorkspaceCreatedControl};

// Keep the fresh creator token inline with the live writer and mutation guards.
#[allow(clippy::large_enum_variant)]
pub(crate) enum WorkspaceControlFile {
    Plain(FreshLifecycleFile),
    Tracked(WorkspaceCreatedControl),
}

impl WorkspaceControlFile {
    pub(crate) fn tracking(&self) -> Option<&WorkspaceCreatedControl> {
        match self {
            Self::Tracked(control) => Some(control),
            Self::Plain(_) => None,
        }
    }
}
