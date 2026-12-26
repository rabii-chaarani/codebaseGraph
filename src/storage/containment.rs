//! Storage-level containment evidence. Never grants authority to persisted PIDs.
mod descriptor;
mod lifecycle;
mod outcome;
mod paths;
mod registry;

#[cfg(any(unix, test))]
pub(crate) use self::descriptor::probe_descriptor;
#[cfg(any(test, windows))]
pub(crate) use self::descriptor::windows_job_name;
#[cfg(test)]
pub(crate) use self::lifecycle::lifecycle_empty_with_owned;
pub(crate) use self::registry::{
    collect_registry, ensure_registry_empty, ensure_retired_registry_empty, probe_registry,
};

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum ContainmentProof {
    Pending,
    UnixFifo {
        path: PathBuf,
        device: u64,
        inode: u64,
    },
    WindowsJob {
        name: String,
    },
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct BuildDescriptorV2 {
    pub version: u32,
    pub build_id: String,
    pub lifecycle_dir: PathBuf,
    pub endpoint: String,
    pub nonce: String,
    pub worker_pid: u32,
    pub guardian_pid: u32,
    pub proof: ContainmentProof,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct ExitOutcome {
    pub success: bool,
    pub code: Option<i32>,
    pub signal: Option<i32>,
    pub high_water_bytes: u64,
    pub cancelled: bool,
    pub containment_empty: bool,
    #[serde(default)]
    pub supervision_error: Option<String>,
}

#[cfg(test)]
mod tests;
