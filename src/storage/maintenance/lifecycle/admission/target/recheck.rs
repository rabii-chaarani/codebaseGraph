mod identity;

use super::super::{AdmissionError, MutationGrant};
use super::PreparedTargetBinding;

impl PreparedTargetBinding {
    pub(crate) fn digest(&self) -> [u8; 32] {
        self.digest
    }
    pub(crate) fn is_legacy(&self) -> bool {
        self.legacy
    }
    pub(crate) fn is_current(&mut self) -> Result<bool, AdmissionError> {
        // Advisory fixed recheck; no mutation authority or user confirmation is
        // implied by this convenience. The real admission repeats these checks.
        self.recheck_identity(&mut || Ok(())).map(|_| true)
    }
    pub(in crate::storage) fn recheck(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        self.recheck_identity(&mut || {
            grant.take_entry()?;
            Ok(())
        })
    }
}
