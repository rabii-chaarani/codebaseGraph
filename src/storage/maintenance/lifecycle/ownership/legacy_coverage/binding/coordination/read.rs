use super::Coordination;
use crate::storage::locks::{
    file_identity, read_coordination_incarnation, FixedControlError as Error,
};
use crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native;
use std::fs::File;

impl Coordination {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage) fn observe(
        file: &File,
    ) -> Result<Self, Error> {
        let identity = file_identity(file).map_err(native)?;
        let incarnation = read_coordination_incarnation(file).map_err(native)?;
        Ok(Self {
            identity,
            incarnation,
        })
    }
}
