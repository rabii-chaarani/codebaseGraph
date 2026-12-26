use super::{ControlFailure, WorkspaceMetadataCreator};
use {
    crate::storage::maintenance::lifecycle::controls::identity_from,
    crate::storage::maintenance::lifecycle::controls::number,
};

pub(super) fn read(entry: &[u8]) -> Result<WorkspaceMetadataCreator, ControlFailure> {
    if entry[0] != 1
        || entry[1..8]
            .iter()
            .chain(&entry[97..104])
            .any(|byte| *byte != 0)
        || entry[96] > 1
        || (entry[96] == 0 && entry[104..120].iter().any(|byte| *byte != 0))
    {
        return Err(ControlFailure::Version);
    }
    Ok(WorkspaceMetadataCreator {
        identity: identity_from(&entry[8..24]),
        operation: entry[24..56].try_into().unwrap(),
        len: number(&entry[56..64]),
        digest: entry[64..96].try_into().unwrap(),
        receipt: (entry[96] == 1).then(|| identity_from(&entry[104..120])),
    })
}
