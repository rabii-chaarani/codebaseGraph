mod headers;
mod identities;

use super::PreparedSourceObservation;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::guard::Observation;
use std::fs::File;

impl PreparedSourceObservation {
    pub(in crate::storage::maintenance::legacy::bootstrap) fn verify(
        &self,
        root: &RootedDirectory,
        gate: &File,
        owner: &File,
        state: &File,
    ) -> Result<&Observation, FixedControlError> {
        let stamp = self.observed.state_stamp;
        stamp.recheck(state)?;
        stamp.recheck(&self.pins.state)?;
        identities::verify(&self.observed.binding, root, &self.pins, gate, owner)?;
        headers::verify(&self.headers, gate, owner)?;
        Ok(&self.observed)
    }
}
