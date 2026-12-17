use super::*;
impl RepositoryIdentity {
    pub(crate) fn maintenance_target(
        &self,
        memory: &crate::storage::maintenance::collection::budget::CleanupMemory,
    ) -> Result<
        crate::storage::maintenance::AccountedMaintenanceTarget,
        crate::storage::maintenance::collection::budget::ResourceLimit,
    > {
        // RepoPaths creates temporary default paths; reserve before any clone
        // or join, including Vec growth, and hold until all temporaries drop.
        let scratch_bytes = self
            .repo_root
            .as_os_str()
            .len()
            .checked_add(512)
            .and_then(|bytes| bytes.checked_mul(16))
            .ok_or(
                crate::storage::maintenance::collection::budget::ResourceLimit::ArithmeticOverflow,
            )?;
        let _scratch = memory.reserve(scratch_bytes)?;
        self.accounted(memory)
    }
    fn accounted(
        &self,
        memory: &crate::storage::maintenance::collection::budget::CleanupMemory,
    ) -> Result<
        crate::storage::maintenance::AccountedMaintenanceTarget,
        crate::storage::maintenance::collection::budget::ResourceLimit,
    > {
        let paths = RepoPaths::derive(&self.repo_root);
        let direct_selected =
            self.explicit_db_path || self.explicit_manifest_path || self.storage_root.is_none();
        crate::storage::maintenance::AccountedMaintenanceTarget::from_paths(
            &self.repo_root,
            &paths.state_dir,
            (!direct_selected)
                .then_some(self.storage_root.as_deref())
                .flatten(),
            direct_selected.then_some((
                self.direct_db_path.as_deref().unwrap_or(&paths.db_path),
                self.direct_manifest_path
                    .as_deref()
                    .unwrap_or(&paths.manifest_path),
            )),
            self.config_path.as_deref(),
            memory,
        )
    }
}
