mod leaf;

use super::Work;

pub(in crate::storage::maintenance::collection::candidate::advance::dispatch) fn operation(
    work: &Work,
) -> &'static str {
    match work {
        Work::Scheduled { .. } => "nested schedule",
        Work::Legacy(_) => "legacy",
        Work::Generation(_) => "generation",
        Work::Backup(_) => "backup",
        Work::Terminal(_) => "terminal workspace",
        Work::WorkspaceRoot { .. } => "workspace root",
        Work::Metadata { .. } => "private metadata",
        Work::Leaf { action, .. } => leaf::label(*action),
    }
}
