mod commit;

use super::super::super::{invalid, AdmissionError, MutationGrant, Problem};
use super::super::update::PreparedControlUpdate;
use super::PrivateMetadataMutation;

impl PrivateMetadataMutation<'_> {
    pub(crate) fn publish_control(
        &mut self,
        update: &PreparedControlUpdate,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        if !self.usable
            || self.recovery_pending != update.recovery
            || self.origin.incarnation != update.incarnation
            || self.committed != update.before
        {
            return Err(invalid(Problem::Changed));
        }
        self.spend(update.effects)?;
        self.usable = false;
        self.write_update(update, grant)?;
        self.committed = Some(update.next);
        self.recovery_pending = false;
        self.usable = true;
        Ok(())
    }
}
