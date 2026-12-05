use crate::storage::maintenance_admission::{AdmissionError, PreparedTargetBinding};
use crate::storage::maintenance_budget::MutationGrant;

use super::{controls, namespace, payload, receipts, BoundChecks};

impl BoundChecks<'_> {
    pub(in crate::storage::maintenance_generations::leaf::mutation::advance) fn verify(
        &self,
        binding: &mut PreparedTargetBinding,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        binding.recheck(grant)?;
        let _current = namespace::verify(
            &self.site.root,
            self.directory,
            (&self.generation, self.generation_len),
            self.current,
            grant,
        )?;
        receipts::verify(&self.site.directory, self.receipts, grant)?;
        let _payload = payload::verify(
            self.site,
            self.leaf.name(),
            self.leaf.stamp(),
            self.detached.as_ref(),
            grant,
        )?;
        controls::verify(self.site, grant)
    }
}
