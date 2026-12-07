use crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;

pub(super) fn workspace_scope_matches(f: &WorkspaceOriginFacts, s: WorkspaceOriginScope) -> bool {
    let b = f.binding;
    b.root == s.root
        && b.coordination == s.coordination
        && b.registration == s.registration
        && b.publication_binding == s.publication_binding
        && b.incarnation == s.incarnation
        && b.registry == s.registry
}
