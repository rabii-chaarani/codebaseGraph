use crate::storage::maintenance::collection::backup::{
    BackupWork, CandidateReport, FixedControlError, MutationGrant,
};

mod apply;
mod report;

impl BackupWork {
    pub(crate) fn advance(
        &mut self,
        grant: &mut MutationGrant,
        _confirmation: Option<
            &crate::storage::maintenance::collection::scheduler::LegacyQuiescenceConfirmation<'_>,
        >,
    ) -> Result<CandidateReport, FixedControlError> {
        let effect = apply::advance(&mut self.action, grant)?;
        Ok(CandidateReport {
            pending: true,
            unknown: self.unknown,
            reasons: u64::from(self.unknown),
            checked_categories: 1 << 1,
            inspected_entries: 1,
            mutated_entries: effect.mutated,
            reclaimed_entries: effect.reclaimed,
            ..Default::default()
        })
    }
}
