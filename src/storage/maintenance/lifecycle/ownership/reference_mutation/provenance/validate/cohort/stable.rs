use crate::error::NativeError;
use crate::storage::locks::path_identity;

use super::{ArtifactRootProducerCapability, Cohort};

impl Cohort {
    pub(in crate::storage::maintenance::lifecycle::ownership::reference_mutation::provenance::validate) fn matches(
        &self,
        owner: &ArtifactRootProducerCapability<'_>,
    ) -> Result<bool, NativeError> {
        // A cohort only identifies the bound use incarnation while the same
        // file is still linked to its recorded path.
        let binding = &owner.binding;
        Ok(self.record.version == 2
            && self.record.root == binding.root
            && self.record.coordination == binding.coordination
            && self.record.coordination_incarnation == binding.incarnation
            && self.file.metadata()?.len() == self.length
            && path_identity(&self.path)? == binding.cohort)
    }
}
