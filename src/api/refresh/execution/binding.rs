use super::RefreshExecutionPlan;
use crate::api::context::resolve_runtime;
use crate::api::context::RepositoryIdentity;
use crate::api::contracts::RepoSelector;
use crate::api::materialization::MaterializeOptions;

impl RefreshExecutionPlan {
    pub(in crate::api::refresh) fn new(
        selector: RepoSelector,
        base_options: MaterializeOptions,
    ) -> Result<Self, String> {
        let identity = RepositoryIdentity::capture(&selector)?;
        Ok(Self {
            selector,
            identity,
            base_options,
        })
    }

    pub(in crate::api::refresh) fn resolve_options(&self) -> Result<MaterializeOptions, String> {
        self.identity.validate()?;
        let runtime = resolve_runtime(&self.selector)?;
        let current = RepositoryIdentity::capture(&self.selector)?;
        if current != self.identity {
            return Err(
                "repository identity changed while refresh was running; restart required"
                    .to_string(),
            );
        }
        runtime.require_graph_write()?;
        let mut options = self.base_options.clone();
        options.source_root = Some(runtime.repo_root);
        options.config = runtime.config_path;
        options.db = Some(runtime.db_path);
        options.manifest = Some(runtime.manifest_path);
        options.storage_root = runtime.storage_root;
        Ok(options)
    }

    pub(in crate::api::refresh) fn identity(&self) -> &RepositoryIdentity {
        &self.identity
    }
}
