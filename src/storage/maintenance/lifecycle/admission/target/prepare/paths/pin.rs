use super::super::super::super::{open_fixed_control, MemoryReservation};
use super::super::{scope::TargetScope, PreparedTargetBinding};
use super::{AdmissionError, BoundConfiguration, FixedControlScratch, Kind, TargetParents};

impl TargetParents {
    pub(in crate::storage::maintenance::lifecycle::admission::target::prepare) fn finish(
        self,
        scope: TargetScope,
        binding: BoundConfiguration,
        mut scratch: FixedControlScratch,
        floor: MemoryReservation,
        digest: [u8; 32],
    ) -> Result<PreparedTargetBinding, AdmissionError> {
        Ok(PreparedTargetBinding {
            digest,
            root: scope.root,
            _root_file: scope.root_file,
            coordination: scope.coordination,
            _coordination_file: scope.coordination_file,
            binding,
            _repository_file: open_fixed_control(
                &self.repository.path,
                Kind::Directory,
                false,
                &mut scratch,
            )?,
            _state_file: open_fixed_control(
                &self.state.path,
                Kind::Directory,
                false,
                &mut scratch,
            )?,
            repository: self.repository,
            state: self.state,
            scratch,
            legacy: scope.legacy,
            _floor: floor,
        })
    }
}
