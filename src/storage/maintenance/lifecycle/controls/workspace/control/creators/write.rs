use super::WorkspaceMetadataCreator;
use crate::storage::maintenance::lifecycle::controls::identity_into;

pub(super) fn creator(bytes: &mut [u8], creator: WorkspaceMetadataCreator) {
    bytes[0] = 1;
    identity_into(&mut bytes[8..24], creator.identity);
    bytes[24..56].copy_from_slice(&creator.operation);
    bytes[56..64].copy_from_slice(&creator.len.to_le_bytes());
    bytes[64..96].copy_from_slice(&creator.digest);
    if let Some(identity) = creator.receipt {
        bytes[96] = 1;
        identity_into(&mut bytes[104..120], identity);
    }
}
