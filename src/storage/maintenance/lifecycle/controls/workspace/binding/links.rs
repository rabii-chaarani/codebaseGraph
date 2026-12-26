use super::super::directory::WorkspaceDirectoryIncarnation;
use super::WorkspaceBinding;
use {
    crate::storage::maintenance::lifecycle::controls::identity_from,
    crate::storage::maintenance::lifecycle::controls::identity_into,
};

pub(super) fn write(bytes: &mut [u8; 512], binding: &WorkspaceBinding) {
    if let Some(parent) = binding.parent_record {
        bytes[9] = 1;
        identity_into(&mut bytes[224..240], parent);
    }
    if let Some(directories) = binding.created_directories {
        bytes[10] = 1;
        identity_into(&mut bytes[256..272], directories[0].identity);
        bytes[288..320].copy_from_slice(&directories[0].nonce);
        identity_into(&mut bytes[272..288], directories[1].identity);
        bytes[320..352].copy_from_slice(&directories[1].nonce);
    }
}

pub(super) fn directories(bytes: &[u8]) -> Option<[WorkspaceDirectoryIncarnation; 2]> {
    (bytes[10] == 1).then(|| {
        [
            WorkspaceDirectoryIncarnation {
                identity: identity_from(&bytes[256..272]),
                nonce: bytes[288..320].try_into().unwrap(),
            },
            WorkspaceDirectoryIncarnation {
                identity: identity_from(&bytes[272..288]),
                nonce: bytes[320..352].try_into().unwrap(),
            },
        ]
    })
}
