use super::{
    configuration::{capture_config_paths, file_signature},
    model::{WatchPaths, WatchRules},
    WatchEventFilter,
};
use crate::api::context::RepoPaths;
#[cfg(test)]
use crate::api::contracts::MaterializationRequest;
use crate::api::materialization::default_excluded_parts;
use crate::api::materialization::read_codebase_graph_ignore;
use crate::api::materialization::read_materialization_config_rules;
use crate::api::materialization::MaterializeOptions;
use crate::profiles::ProfileSet;
use crate::storage::layout::direct::DirectLayout;
use std::env;
use std::path::Path;
use std::path::PathBuf;

pub(super) fn protected_roots(
    source_root: &Path,
    storage_root: Option<&Path>,
    db_path: Option<&Path>,
    manifest_path: Option<&Path>,
) -> Vec<PathBuf> {
    let mut roots = vec![source_root.join(".codebaseGraph")];
    roots.extend(storage_root.map(Path::to_path_buf));
    roots.extend(db_path.map(Path::to_path_buf));
    roots.extend(manifest_path.map(Path::to_path_buf));
    if storage_root.is_none() {
        if let (Some(db_path), Some(manifest_path)) = (db_path, manifest_path) {
            roots.push(DirectLayout::new(db_path, manifest_path).artifact_root_path());
        }
    }
    roots.sort();
    roots.dedup();
    roots
}

pub(super) fn config_path_for(source_root: &Path) -> PathBuf {
    RepoPaths::derive(source_root).config_path
}

impl WatchEventFilter {
    #[cfg(test)]
    pub(crate) fn from_request(
        source_root: &Path,
        request: &MaterializationRequest,
    ) -> Result<Self, String> {
        Self::from_patterns(
            source_root,
            request.repo.config_path.clone(),
            request.include_patterns.clone(),
            request.exclude_patterns.clone(),
            protected_roots(
                source_root,
                None,
                request.repo.db_path.as_deref(),
                request.repo.manifest_path.as_deref(),
            ),
        )
    }

    pub(crate) fn from_options(
        source_root: &Path,
        options: &MaterializeOptions,
    ) -> Result<Self, String> {
        Self::from_patterns(
            source_root,
            options.config.clone(),
            options.include_patterns.clone(),
            options.exclude_patterns.clone(),
            protected_roots(
                source_root,
                options.storage_root.as_deref(),
                options.db.as_deref(),
                options.manifest.as_deref(),
            ),
        )
    }

    pub(super) fn from_patterns(
        source_root: &Path,
        config_path: Option<PathBuf>,
        mut include_patterns: Vec<String>,
        mut exclude_patterns: Vec<String>,
        protected_roots: Vec<PathBuf>,
    ) -> Result<Self, String> {
        let config_path = config_path.unwrap_or_else(|| config_path_for(source_root));
        let config_rules = read_materialization_config_rules(&config_path)?;
        let mut configuration = capture_config_paths(source_root, config_path);
        include_patterns.splice(0..0, config_rules.include_patterns);
        exclude_patterns.splice(0..0, config_rules.exclude_patterns);
        let ignore_patterns = read_codebase_graph_ignore(source_root)?;
        configuration.ignore_signature = file_signature(&configuration.ignore_path);
        Ok(Self {
            paths: WatchPaths {
                source_root: source_root.to_path_buf(),
                current_dir: env::current_dir().unwrap_or_else(|_| source_root.to_path_buf()),
                protected_roots,
            },
            configuration,
            rules: WatchRules {
                excluded_parts: default_excluded_parts().into_iter().collect(),
                include_patterns,
                exclude_patterns,
                ignore_patterns,
                profiles: ProfileSet::new(&[]),
            },
        })
    }
}
