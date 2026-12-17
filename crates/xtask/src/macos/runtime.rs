mod payload;
mod relocate;
mod signing;
use super::{package::executable_paths, validate_package, PAYLOAD_FILES};
use std::path::Path;

/// Copy and relocate the two OpenSSL dylibs beside the already-staged binaries.
pub fn stage_runtime(library_dir: &Path, package: &Path) -> Result<(), String> {
    let (graph, wiki) = executable_paths(package)?;
    payload::copy(library_dir, package)?;
    let ssl = package.join(PAYLOAD_FILES[0]);
    let crypto = package.join(PAYLOAD_FILES[1]);
    relocate::apply(&graph, &wiki, &ssl, &crypto)?;
    signing::finish(&graph, &wiki, &ssl, &crypto)?;
    validate_package(package)
}
