use crate::workflows::check_workflows_command;
use crate::{
    graph_smoke::smoke_artifact,
    release_metadata::{verify_crate_size, verify_release_version},
    wiki_smoke::smoke_wiki_artifact,
};
use std::path::Path;

pub(super) fn run(command: &str, mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut required = |what: &str| {
        args.next()
            .ok_or_else(|| format!("{command} requires {what}"))
    };
    match command {
        "check-workflows" => check_workflows_command(),
        "smoke-artifact" => smoke_artifact(Path::new(&required("a binary path")?)),
        "smoke-wiki-artifact" => smoke_wiki_artifact(Path::new(&required("a binary path")?)),
        "verify-release-version" => verify_release_version(&required("a vX.Y.Z tag")?),
        "verify-crate-size" => verify_crate_size(Path::new(&required("a .crate path")?)),
        _ => Err(format!("unknown xtask command: {command}")),
    }
}
