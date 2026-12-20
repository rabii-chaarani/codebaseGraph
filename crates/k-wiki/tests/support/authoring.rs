use k_wiki::{
    api::OkfWikiApi,
    authoring::{
        AuthoringConfig, AuthoringService, BundleRoot, NoopRefreshNotifier, NoopValidator,
        RepositoryRoot,
    },
    service::LocalWikiService,
};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub(super) fn docs_api(root: &Path) -> (PathBuf, OkfWikiApi<LocalWikiService>) {
    let repository = root.join("repository");
    let bundle = repository.join("docs");
    fs::create_dir_all(&bundle).expect("create bundle");
    fs::write(
        bundle.join("index.md"),
        "---\nokf_version: '0.1'\ntitle: Docs\n---\n# Docs\n",
    )
    .expect("write root index");
    let authoring = AuthoringService::new(
        AuthoringConfig {
            repositories: vec![RepositoryRoot {
                id: "repo".into(),
                root_path: repository,
            }],
            bundles: vec![BundleRoot {
                id: "docs".into(),
                repository_id: "repo".into(),
                root_path: bundle.clone(),
            }],
        },
        NoopValidator,
        NoopRefreshNotifier,
    )
    .expect("configure authoring");
    let api = LocalWikiService::new(vec![bundle.clone()])
        .with_authoring(authoring)
        .into_api();
    (bundle, api)
}
