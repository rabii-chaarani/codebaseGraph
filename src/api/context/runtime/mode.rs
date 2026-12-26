use super::*;
impl RepoRuntime {
    pub(crate) fn storage_format(&self) -> &'static str {
        match self.storage_mode {
            StorageMode::Direct => "direct",
            StorageMode::LegacyManagedV1 => "legacy_v1",
            StorageMode::ManagedV2 => "managed_v2",
        }
    }

    pub(crate) fn require_graph_write(&self) -> Result<(), String> {
        if self.legacy_schema_version().is_some() {
            return Err(format!(
                "legacy installed graph storage requires reinstall before writes; run `{}`",
                self.reinstall_command()
            ));
        }
        Ok(())
    }

    pub(crate) fn release_read_leases(&mut self) {
        self.active_read = None;
        self.direct_read = None;
    }

    pub(crate) fn legacy_schema_version(&self) -> Option<u64> {
        matches!(self.storage_mode, StorageMode::LegacyManagedV1).then_some(1)
    }

    pub(crate) fn remediation(&self) -> Option<String> {
        self.legacy_schema_version()
            .map(|_| format!("Run `{}`.", self.reinstall_command()))
    }

    fn reinstall_command(&self) -> String {
        format!(
            "codebase-graph reinstall --repo-root {}",
            self.repo_root.display()
        )
    }
}
