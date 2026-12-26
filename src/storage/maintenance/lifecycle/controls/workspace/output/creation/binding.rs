use crate::storage::locks::FileIdentity;
use {
    crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding,
    crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding,
};

pub(in super::super) fn created(
    startup: &WorkspaceStartupBinding,
    parent: FileIdentity,
    output: FileIdentity,
    operation: [u8; 32],
    name: &[u8],
) -> WorkspaceOutputBinding {
    let mut encoded = [0; 255];
    encoded[..name.len()].copy_from_slice(name);
    WorkspaceOutputBinding {
        scope: crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope {
            root: startup.scope.root,
            coordination: startup.scope.owner,
            registration: startup.scope_file,
            publication_binding: startup.scope.publication_binding,
            incarnation: startup.scope.nonce,
            registry: startup.scope.origins,
        },
        parent,
        output,
        operation,
        name: encoded,
        name_len: name.len() as u8,
    }
}
