use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_stream::{
    protocol::frame::kind::LegacyFrameKind, protocol::header::phase::Phase,
};

pub(super) fn check(
    phase: Phase,
    staging: bool,
    kind: LegacyFrameKind,
) -> Result<(), FixedControlError> {
    let association = matches!(
        kind,
        LegacyFrameKind::CacheCertificate
            | LegacyFrameKind::AssociationCheckpoint
            | LegacyFrameKind::NativeCohort
    );
    let type_matches = association != staging;
    let phase_matches = staging
        || kind == LegacyFrameKind::NativeCohort
        || match phase {
            Phase::Running => kind == LegacyFrameKind::CacheCertificate,
            Phase::AwaitCheckpoint => kind == LegacyFrameKind::AssociationCheckpoint,
            _ => true,
        };
    if type_matches && phase_matches {
        Ok(())
    } else {
        Err(FixedControlError::Invalid(
            FixedControlProblem::InvalidRecord,
        ))
    }
}
