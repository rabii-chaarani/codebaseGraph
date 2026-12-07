use super::{RowEvent, StagingField, ValidationIssue};

impl RowEvent<'_, '_> {
    pub(super) fn connector(&mut self) -> Result<(), ValidationIssue> {
        use StagingField::{Empty as E, Field as F};
        let profile = self.row.profile;
        self.send(100 + u64::from(profile.from), false, [F(0), E, E, E, E])?;
        self.send(100 + u64::from(profile.to), false, [F(1), E, E, E, E])?;
        let target = profile.table >= 87;
        let edge = profile.table - if target { 87 } else { 62 };
        let fields = if target {
            [F(0), F(1), E, E, E]
        } else {
            [F(1), F(0), E, E, E]
        };
        self.send(
            1000 + u64::from(edge) * 2 + u64::from(target),
            false,
            fields,
        )
    }
}
