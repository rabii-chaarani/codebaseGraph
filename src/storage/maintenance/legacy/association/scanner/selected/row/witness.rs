use super::{classification::domain::Domain, LegacyIssue, Rows, Scope};
use crate::storage::maintenance::inspection::validation::{Span, WitnessEvent};
use crate::storage::maintenance::legacy::association::WitnessKey;

pub(super) fn emit(
    scope: &Scope<'_>,
    rows: &mut Rows<'_>,
    domain: Domain,
    projected: [Span; 5],
) -> Result<(), LegacyIssue> {
    (rows.emit)(WitnessEvent {
        domain: domain as u64,
        native: false,
        ordinal: *rows.ordinal,
        fields: projected.map(|span| {
            Some(WitnessKey::Cache {
                key: scope.record.key,
                logical_len: None,
                stamp: scope.binding.stamp,
                span,
            })
        }),
    })?;
    Ok(())
}
