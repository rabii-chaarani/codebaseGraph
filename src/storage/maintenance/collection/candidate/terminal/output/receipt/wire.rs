use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use crate::storage::maintenance::lifecycle::controls::workspace_receipt_nonce;
pub(in crate::storage::maintenance::collection::candidate::terminal::output) use
    crate::storage::maintenance::lifecycle::origin::decode_workspace_output_origin as decode;

pub(in crate::storage::maintenance::collection::candidate::terminal::output) fn nonce(
    fact: &WorkspaceOriginFacts,
) -> [u8; 32] {
    let binding = fact.binding;
    workspace_receipt_nonce(
        binding.scope.incarnation,
        binding.parent,
        binding.output,
        binding.operation,
    )
}
