use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

pub(super) fn workspace_scope_matches(f: &WorkspaceOriginFacts, s: WorkspaceOriginScope) -> bool {
    f.binding.scope == s
}
