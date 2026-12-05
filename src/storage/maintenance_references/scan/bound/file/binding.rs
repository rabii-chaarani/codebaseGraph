use super::{File, ManifestObservation};
use crate::storage::{
    locks::{FixedControlKind, FixedFileStamp},
    maintenance_references::{scan::control, ReferenceIssue},
};

impl ManifestObservation {
    pub(in crate::storage::maintenance_references::scan) fn new(
        file: File,
    ) -> Result<Self, ReferenceIssue> {
        let stamp = FixedFileStamp::capture(&file, FixedControlKind::File).map_err(control)?;
        Ok(Self { file, stamp })
    }

    pub(in crate::storage::maintenance_references::scan) fn recheck(
        &self,
        current: &File,
    ) -> Result<(), ReferenceIssue> {
        self.stamp.recheck(current).map_err(control)
    }
}
