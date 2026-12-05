use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance_legacy_bootstrap::LegacyClosedVersion;
use crate::storage::maintenance_legacy_guard::LegacyPhase;
use crate::storage::maintenance_legacy_stream::{
    protocol::header::wire::read, protocol::wire::checksum::checked,
};

pub(super) fn validate(p: &[u8]) -> Result<(), FixedControlError> {
    let invalid = || FixedControlError::Invalid(FixedControlProblem::InvalidRecord);
    if p.len() != 3968 || &p[..8] != b"CGLGNCP1" || !checked(p) {
        return Err(invalid());
    }
    let original = read::state(&p[8..2056])?;
    let retiring = LegacyClosedVersion::decode_checkpoint(p[2056..2568].try_into().unwrap())?;
    if (
        original.intent.done(),
        original.identity.is_association(),
        retiring.phase(),
    ) != (true, true, LegacyPhase::Retiring)
        || !retiring.same_job_source(
            &original
                .identity
                .source
                .closed_version()
                .ok_or_else(invalid)?,
        )
    {
        return Err(invalid());
    }
    Ok(())
}
