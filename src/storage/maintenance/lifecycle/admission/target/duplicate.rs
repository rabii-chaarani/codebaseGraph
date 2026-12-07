use super::super::{AdmissionError, CleanupMemory, FixedControlScratch};
use super::PreparedTargetBinding;

impl PreparedTargetBinding {
    pub(crate) fn duplicate(&self, memory: &CleanupMemory) -> Result<Self, AdmissionError> {
        let floor = memory
            .reserve(self._floor.remaining())
            .map_err(AdmissionError::Resource)?;
        let binding = self
            .binding
            .duplicate(memory)
            .map_err(AdmissionError::Resource)?;
        let scratch = FixedControlScratch::new(
            memory
                .reserve(FixedControlScratch::required_bytes())
                .map_err(AdmissionError::Resource)?,
        )?;
        Ok(Self {
            digest: self.digest,
            root: self.root.clone(),
            _root_file: self._root_file.try_clone()?,
            coordination: self.coordination.clone(),
            _coordination_file: self
                ._coordination_file
                .as_ref()
                .map(std::fs::File::try_clone)
                .transpose()?,
            binding,
            repository: self.repository.clone(),
            state: self.state.clone(),
            _repository_file: self._repository_file.try_clone()?,
            _state_file: self._state_file.try_clone()?,
            scratch,
            legacy: self.legacy,
            _floor: floor,
        })
    }
}
