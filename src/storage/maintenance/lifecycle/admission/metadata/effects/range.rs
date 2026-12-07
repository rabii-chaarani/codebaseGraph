#[cfg(test)]
mod cut;
#[cfg(test)]
pub(crate) use cut::METADATA_WRITE_CUT;

use super::super::super::{invalid, AdmissionError, MutationGrant, Problem};
use super::{File, PrivateMetadataMutation};

impl PrivateMetadataMutation<'_> {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata) fn range(
        &mut self,
        file: &File,
        offset: u64,
        bytes: &[u8],
        grant: &mut MutationGrant,
    ) -> Result<(), AdmissionError> {
        if bytes.len() > self.read.len() {
            return Err(invalid(Problem::BufferTooSmall));
        }
        grant.check_time()?;
        crate::storage::locks::write_fixed_range(file, offset, bytes, grant)?;
        #[cfg(test)]
        cut::after_write();
        grant.check_time()?;
        crate::storage::locks::read_fixed_range(file, offset, &mut self.read[..bytes.len()])?;
        if self.read[..bytes.len()] != *bytes {
            return Err(invalid(Problem::Changed));
        }
        grant.check_time()?;
        Ok(())
    }
}
