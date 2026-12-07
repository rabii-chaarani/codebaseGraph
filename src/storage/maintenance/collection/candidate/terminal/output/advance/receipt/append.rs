use super::{Apply, FixedControlError, MutationGrant};
use crate::storage::locks::read_fixed_range;
use std::io::{Seek, SeekFrom, Write};

impl Apply<'_> {
    pub(in crate::storage::maintenance::collection::candidate::terminal::output::advance) fn append(
        &mut self,
        grant: &mut MutationGrant,
    ) -> Result<(), FixedControlError> {
        let offset = self.work.receipt.append_offset;
        grant.check_time()?;
        self.receipt.seek(SeekFrom::Start(offset))?;
        self.receipt.write_all(&self.work.frame)?;
        self.receipt.sync_all()?;
        let mut actual = [0; 512];
        read_fixed_range(self.receipt, offset, &mut actual)?;
        if actual != self.work.frame {
            return Err(Self::invalid());
        }
        Ok(())
    }
}
