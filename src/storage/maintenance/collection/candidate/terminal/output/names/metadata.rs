use crate::storage::maintenance::lifecycle::controls::PreparedTerminalWorkspace;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn workspace_registered_metadata(
    origin: &WorkspaceOriginFacts,
    ready: &PreparedTerminalWorkspace,
) -> bool {
    origin.control
        && origin.binding.parent == origin.binding.scope.root
        && ready.metadata_proofs().iter().flatten().any(|proof| {
            proof.identity == origin.binding.output
                && proof.operation == origin.binding.operation
                && proof.receipt == Some(origin.receipt)
        })
}
