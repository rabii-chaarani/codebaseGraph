pub(super) mod checksum;
mod promote;
pub(super) mod shadow;
mod sidecars;

pub(super) use promote::promote_database_bundle;
#[cfg(test)]
pub(super) use sidecars::sidecar_checksums;
pub(super) use sidecars::validate_sidecar_checksums;

use std::path::{Path, PathBuf};

fn sidecar_path(database: &Path, suffix: &str) -> PathBuf {
    PathBuf::from(format!("{}.{suffix}", database.display()))
}
