mod fixture;
use super::{install_macos_package, NativeTarget};
use crate::support::sha256_file;
use std::{collections::BTreeMap, path::Path};

pub(crate) fn verify_macos_install_rejects_bad_runtime(
    source: &Path,
    destination: &Path,
    staging: &Path,
) -> Result<(), String> {
    let target = NativeTarget::MacosArm64;
    let before = target
        .payload_files()
        .into_iter()
        .map(|name| sha256_file(&destination.join(name)).map(|digest| (name, digest)))
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    for failure in ["missing", "corrupt", "incompatible"] {
        let broken = fixture::build(target, source, staging, failure)?;
        for dry_run in [true, false] {
            if install_macos_package(&broken, destination, dry_run).is_ok() {
                return Err(format!("installer accepted {failure} bundled runtime"));
            }
            for (name, digest) in &before {
                if sha256_file(&destination.join(name))? != *digest {
                    return Err(format!("{failure} runtime changed installed {name}"));
                }
            }
        }
    }
    Ok(())
}
