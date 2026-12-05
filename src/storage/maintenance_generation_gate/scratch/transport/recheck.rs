use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use crate::storage::maintenance_generation_gate::files::recheck::recheck;
use crate::storage::maintenance_generation_gate::gate::names::binding::START_BINDING;
use crate::storage::maintenance_generation_gate::gate::names::images::{
    START_DATA, START_SELECTOR,
};
use crate::storage::maintenance_generation_gate::scratch::RemovalScratch;

impl RemovalScratch {
    pub(in crate::storage::maintenance_generation_gate) fn recheck(
        &self,
        root: &RootedDirectory,
    ) -> Result<(), NativeError> {
        if self.position != 0 {
            return Err(NativeError::InvalidInput(
                "generation_gate_preparation_consumed".into(),
            ));
        }
        for (i, name) in [START_BINDING, START_SELECTOR, START_DATA[0], START_DATA[1]]
            .into_iter()
            .enumerate()
        {
            recheck(self.source[i], &root.open_readonly_file(name)?)?;
        }
        Ok(())
    }
}
