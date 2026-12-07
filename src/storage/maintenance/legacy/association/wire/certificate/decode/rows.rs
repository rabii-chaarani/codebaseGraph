use super::{get_u64, LegacyIssue, LEGACY_CERTIFICATE_BYTES};
use crate::storage::maintenance::legacy::association::{LegacyProjectedFact, Span};

mod fact;

pub(super) fn read(
    bytes: &[u8; LEGACY_CERTIFICATE_BYTES],
    rows: u64,
    len: u64,
) -> Result<[LegacyProjectedFact; 5], LegacyIssue> {
    let mut facts = [LegacyProjectedFact {
        domain: 0,
        ordinal: 0,
        fields: [Span::default(); 5],
    }; 5];
    let mut domains = [0u8; 4];
    for (index, item) in facts.iter_mut().enumerate() {
        *item = fact::read(&bytes[160 + index * 96..256 + index * 96], rows, len)?;
        domains[(item.domain - 1) as usize] += 1;
    }
    if domains != [1, 1, 1, 2] {
        return Err(LegacyIssue::Unknown);
    }
    Ok(facts)
}
