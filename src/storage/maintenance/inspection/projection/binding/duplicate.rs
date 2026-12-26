use super::BoundConfiguration;
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ResourceLimit,
};

impl BoundConfiguration {
    pub(in crate::storage) fn duplicate(
        &self,
        memory: &CleanupMemory,
    ) -> Result<Self, ResourceLimit> {
        let paths = memory.reserve(self._paths.remaining())?;
        let projected_paths = self
            ._projected_paths
            .as_ref()
            .map(|charge| memory.reserve(charge.remaining()))
            .transpose()?;
        Ok(Self {
            storage: self.storage.clone(),
            direct: self.direct.clone(),
            config_path: self.config_path.clone(),
            config_stamp: self.config_stamp,
            repository: self.repository,
            state: self.state,
            _paths: paths,
            _projected_paths: projected_paths,
        })
    }
}
