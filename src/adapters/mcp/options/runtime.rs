use super::{settings::*, McpServeOptions};
use crate::api::context::read_selected_install_config;
impl McpServeOptions {
    pub(crate) fn runtime_settings(&self) -> Result<McpRuntimeSettings, String> {
        let mut settings = read_selected_install_config(&self.repo_selector())?
            .map(settings_from_install_config)
            .unwrap_or_default();
        if let Some(value) = self.refresh_policy {
            settings.refresh_policy = value;
            settings.explicit_overrides.policy = true;
        }
        if let Some(value) = self.refresh_backend {
            settings.refresh_backend = value;
            settings.explicit_overrides.backend = true;
        }
        if let Some(value) = self.spill_chunk_mib {
            settings.spill_chunk_mib = value;
            settings.explicit_overrides.spill_chunk_mib = true;
        }
        if let Some(value) = self.max_parallelism {
            settings.max_parallelism = value;
            settings.explicit_overrides.max_parallelism = true;
        }
        validate_runtime_settings(settings)
    }
}
use crate::api::{
    context::{
        GraphRefreshBackend, GraphRefreshPolicy, DEFAULT_MAX_PARALLELISM, DEFAULT_SPILL_CHUNK_MIB,
    },
    RefreshConfigOverrides,
};
impl Default for McpRuntimeSettings {
    fn default() -> Self {
        Self {
            refresh_policy: GraphRefreshPolicy::Leader,
            refresh_backend: GraphRefreshBackend::Auto,
            reconcile_interval_ms: crate::api::context::DEFAULT_RECONCILE_INTERVAL_MS,
            include_fts: true,
            spill_chunk_mib: DEFAULT_SPILL_CHUNK_MIB,
            max_parallelism: DEFAULT_MAX_PARALLELISM,
            explicit_overrides: RefreshConfigOverrides::default(),
        }
    }
}
