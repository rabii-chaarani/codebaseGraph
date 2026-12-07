mod rename;

use super::{absent, Apply, CandidateReport, FixedControlError, MutationGrant};
use crate::storage::locks::{created_file_nonce, FixedControlKind, FixedFileStamp};

impl Apply<'_> {
    pub(super) fn ensure_detached(
        &self,
        private: &[u8],
        grant: &mut MutationGrant,
        report: &mut CandidateReport,
    ) -> Result<bool, FixedControlError> {
        match self.root.open_existing(private) {
            Ok(file) => {
                if Some(FixedFileStamp::capture(&file, FixedControlKind::File)?)
                    != self.work.payload.stamp
                    || created_file_nonce(&file)? != Some(self.work.origin.binding.operation)
                {
                    return Err(Self::invalid());
                }
                Ok(true)
            }
            Err(error) if absent(&error) => {
                self.rename_payload(private, grant, report)?;
                // Reprepare off authority to seal the exact observed post-rename stamp.
                Ok(false)
            }
            Err(error) => Err(error.into()),
        }
    }
}
