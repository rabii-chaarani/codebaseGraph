use crate::storage::maintenance::legacy::association::{
    FixedFileStamp, LegacyProjectedFact, Span, ValidationIssue, WitnessEvent, WitnessKey,
};

use super::Facts;

impl Facts {
    pub(in super::super) fn push(
        &mut self,
        key: [u8; 32],
        stamp: FixedFileStamp,
        event: WitnessEvent<WitnessKey>,
    ) -> Result<(), ValidationIssue> {
        let selected = self
            .selected
            .get_mut(self.count)
            .ok_or(ValidationIssue::Schema)?;
        let mut fields = [Span::default(); 5];
        for (out, field) in fields.iter_mut().zip(event.fields) {
            match field {
                Some(WitnessKey::Cache {
                    key: found,
                    logical_len: None,
                    stamp: saved,
                    span,
                }) if found == key && saved == stamp => *out = span,
                _ => return Err(ValidationIssue::Schema),
            }
        }
        *selected = LegacyProjectedFact {
            domain: event.domain,
            ordinal: event.ordinal,
            fields,
        };
        self.count += 1;
        Ok(())
    }
}
