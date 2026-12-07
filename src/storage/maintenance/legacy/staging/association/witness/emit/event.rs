use super::{RowEvent, StagingField, StagingKey, ValidationIssue, WitnessEvent};

impl RowEvent<'_, '_> {
    #[inline(never)]
    pub(super) fn send(
        &mut self,
        domain: u64,
        native: bool,
        fields: [StagingField; 5],
    ) -> Result<(), ValidationIssue> {
        let fields = fields.map(|field| match field {
            StagingField::Empty => StagingKey::Empty,
            StagingField::Known(index) => StagingKey::Known(index),
            StagingField::Field(field) => StagingKey::Field {
                row: *self.row,
                field,
            },
            StagingField::FileSupportId => StagingKey::FileSupportId(*self.row),
        });
        (self.emit)(WitnessEvent {
            domain,
            native,
            ordinal: self.row.ordinal,
            fields: fields.map(Some),
        })
    }

    pub(super) fn declaration(&mut self) -> Result<(), ValidationIssue> {
        use StagingField::{Empty as E, Field as F};
        let domain = 100 + u64::from(self.row.profile.table);
        let fields = [F(0), E, E, E, E];
        self.send(domain, true, fields)?;
        self.send(domain, false, fields)
    }
}
