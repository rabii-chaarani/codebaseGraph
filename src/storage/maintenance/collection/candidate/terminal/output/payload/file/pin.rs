use super::File;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::candidate::CandidateError;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

pub(super) fn open(
    registry: &RootedDirectory,
    origin: &WorkspaceOriginFacts,
) -> Result<Option<File>, CandidateError> {
    #[cfg(unix)]
    {
        use crate::storage::maintenance::lifecycle::controls::workspace_fifo_pin_name;
        let pin = workspace_fifo_pin_name(&origin.binding);
        let output = origin.binding.output;
        super::optional::file(
            registry
                .open_pinned_fifo(&pin, output, 2)
                .or_else(|_| registry.open_pinned_fifo(&pin, output, 1)),
        )
    }
    #[cfg(not(unix))]
    {
        let _ = (registry, origin);
        Ok(None)
    }
}
