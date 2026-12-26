use super::super::Witnesses;
use super::{event, identity, Stream};
use crate::storage::maintenance::legacy::association::{
    chain_certificate, LegacyCacheCertificate, LegacyIssue, ValidationIssue, WitnessEvent,
    WitnessKey,
};

impl Stream {
    pub(in super::super) fn advance(
        &mut self,
        held: &Witnesses<'_>,
        certificate: LegacyCacheCertificate,
        emit: &mut dyn FnMut(WitnessEvent<WitnessKey>) -> Result<(), ValidationIssue>,
    ) -> Result<(), LegacyIssue> {
        if (held.cancel)() {
            return Err(LegacyIssue::Cancelled);
        }
        identity::require_current(held, &certificate)?;
        for fact in certificate.facts {
            emit(event::project(&certificate, fact, self.ordinal)?)?;
        }
        self.ordinal = self
            .ordinal
            .checked_add(certificate.rows)
            .ok_or(LegacyIssue::Unknown)?;
        chain_certificate(&mut self.chain, &certificate)?;
        self.count = self.count.checked_add(1).ok_or(LegacyIssue::Unknown)?;
        identity::require_current(held, &certificate)
    }
}
