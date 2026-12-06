mod certificate;

use crate::storage::locks::{FixedControlError, FixedControlProblem};
use crate::storage::maintenance::collection::budget::CleanupMemory;
use crate::storage::maintenance::legacy::stream::replay::LegacyStreamReplay;
use {
    crate::storage::maintenance::legacy::association::LegacyCacheCertificate,
    crate::storage::maintenance::legacy::association::LegacyIssue,
    crate::storage::maintenance::legacy::association::ReplayLegacyCertificates,
};

impl ReplayLegacyCertificates for LegacyStreamReplay<'_> {
    fn replay(
        &self,
        memory: &CleanupMemory,
        emit: &mut dyn FnMut(LegacyCacheCertificate) -> Result<(), LegacyIssue>,
    ) -> Result<(), LegacyIssue> {
        if self.state.identity.is_staging() {
            return Err(LegacyIssue::Unknown);
        }
        let mut consumer = None;
        let result = self.scan_committed(memory, &mut |_, _, frame| {
            if let Some(cert) = certificate::from_frame(frame)? {
                if let Err(error) = emit(cert) {
                    consumer = Some(error);
                    return Err(FixedControlError::Invalid(
                        FixedControlProblem::InvalidRecord,
                    ));
                }
            }
            Ok(())
        });
        if let Some(error) = consumer {
            return Err(error);
        }
        result.map_err(legacy_error)
    }
}

fn legacy_error(e: FixedControlError) -> LegacyIssue {
    match e {
        FixedControlError::Resource(e) => LegacyIssue::Resource(e),
        FixedControlError::Io(e) => LegacyIssue::Io(e.kind()),
        _ => LegacyIssue::Unknown,
    }
}
