mod installed;
use crate::graph_smoke::smoke_artifact;
use crate::native_package::dry_run_installer;
use crate::native_package::extract_and_validate_native_archive;
use crate::native_target::NativeTarget;
use crate::wiki_smoke::smoke_wiki_artifact;
use std::path::Path;

pub(super) fn verify(
    target: NativeTarget,
    staging: &Path,
    archive_path: &Path,
) -> Result<(), String> {
    let extracted = staging.join("extracted");
    let install_bin = staging.join("install-bin");
    let (graph_name, wiki_name) = target.binary_names();
    extract_and_validate_native_archive(archive_path, target, &extracted)?;
    dry_run_installer(target, &extracted, &install_bin)?;
    if target == NativeTarget::MacosArm64 {
        installed::verify(&extracted, staging, graph_name, wiki_name)?;
    } else {
        smoke_artifact(&extracted.join(graph_name))?;
        smoke_wiki_artifact(&extracted.join(wiki_name))?;
    }
    Ok(())
}
