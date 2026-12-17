use crate::api::contracts::McpTransport;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use std::path::PathBuf;

mod descriptor;
mod endpoint;
mod options;
mod target;
pub use descriptor::*;
pub use endpoint::*;
pub use options::*;
pub use target::*;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerRegistration {
    pub command: String,
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default)]
    pub transport: String,
}

#[cfg(test)]
#[test]
fn locality_labels_are_stable() {
    assert_eq!(
        target::McpTargetLocality::RepositoryLocal.as_str(),
        "repository_local"
    );
    assert_eq!(target::McpTargetLocality::Manual.as_str(), "manual");
}
