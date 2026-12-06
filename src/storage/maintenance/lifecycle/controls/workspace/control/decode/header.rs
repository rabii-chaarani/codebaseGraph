use super::super::{disposition, phase, WorkspaceDisposition, WorkspacePhase};
use super::ControlFailure;

pub(super) fn read(bytes: &[u8]) -> Result<(WorkspacePhase, WorkspaceDisposition), ControlFailure> {
    if bytes.len() != 456
        || &bytes[..8] != b"CGWCTL01"
        || bytes[10..16].iter().any(|byte| *byte != 0)
    {
        return Err(ControlFailure::Version);
    }
    Ok((phase::decode(bytes[8])?, disposition::decode(bytes[9])?))
}
