use super::super::super::super::wire::{checksum_matches, field};
use super::super::super::WorkspaceOriginPhase;
use super::super::{image::WorkspaceFrame, CHECKSUM};

pub(super) fn phase(bytes: &WorkspaceFrame) -> Option<WorkspaceOriginPhase> {
    if &bytes[..8] != b"CGWOUT01"
        || bytes[10] > 3
        || bytes[11..16]
            .iter()
            .chain(&bytes[759..CHECKSUM])
            .any(|byte| *byte != 0)
        || !checksum_matches(bytes, CHECKSUM)
        || field::<32>(bytes, 16) == [0; 32]
        || field::<32>(bytes, 48) == [0; 32]
    {
        return None;
    }
    match (bytes[8], bytes[10]) {
        (0, _) => Some(WorkspaceOriginPhase::Bound),
        (1, 0) => Some(WorkspaceOriginPhase::Complete),
        _ => None,
    }
}
