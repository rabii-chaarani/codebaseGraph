use crate::storage::maintenance::legacy::association::{
    LegacyCacheCertificate, LegacyProjectedFact, ValidationIssue, WitnessEvent, WitnessKey,
};

pub(super) fn project(
    certificate: &LegacyCacheCertificate,
    fact: LegacyProjectedFact,
    offset: u64,
) -> Result<WitnessEvent<WitnessKey>, ValidationIssue> {
    Ok(WitnessEvent {
        domain: fact.domain,
        native: false,
        ordinal: offset
            .checked_add(fact.ordinal)
            .ok_or(ValidationIssue::Overflow)?,
        fields: fact.fields.map(|span| {
            Some(WitnessKey::Cache {
                key: certificate.key,
                logical_len: certificate.logical_len,
                stamp: certificate.stamp,
                span,
            })
        }),
    })
}
