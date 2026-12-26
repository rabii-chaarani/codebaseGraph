use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::collection::budget::MutationGrant;

use crate::storage::maintenance::lifecycle::generation_gate::retirement::grant::grant_error;
use crate::storage::maintenance::lifecycle::generation_gate::scratch::RemovalScratch;

mod write;

impl RemovalScratch {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn run(
        &mut self,
        root: &RootedDirectory,
        end: usize,
        grant: &mut MutationGrant,
    ) -> Result<(), NativeError> {
        while self.position < end {
            #[cfg(test)]
            if self.fail_after == Some(self.position) {
                return Err(NativeError::InvalidInput(
                    "injected_generation_transport_fault".into(),
                ));
            }
            grant.check_time().map_err(grant_error)?;
            write::step(
                root,
                [
                    self.binding.selector,
                    self.binding.data[0],
                    self.binding.data[1],
                ],
                &self.steps[self.position],
                &mut self.readback,
                grant,
            )?;
            self.position += 1;
        }
        Ok(())
    }
}
