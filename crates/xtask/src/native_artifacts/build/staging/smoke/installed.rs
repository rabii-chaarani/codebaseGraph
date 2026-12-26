use crate::{
    graph_smoke::smoke_artifact,
    macos,
    native_package::{install_macos_package, verify_macos_install_rejects_bad_runtime},
    wiki_smoke::smoke_wiki_artifact,
};
use std::path::Path;
pub(super) fn verify(
    extracted: &Path,
    staging: &Path,
    graph_name: &str,
    wiki_name: &str,
) -> Result<(), String> {
    macos::validate_package(extracted)?;
    let installed = staging.join("installed bin with spaces");
    install_macos_package(extracted, &installed, false)?;
    macos::validate_package(&installed)?;
    smoke_artifact(&installed.join(graph_name))?;
    smoke_wiki_artifact(&installed.join(wiki_name))?;
    verify_macos_install_rejects_bad_runtime(extracted, &installed, staging)?;
    Ok(())
}
