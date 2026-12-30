mod available;
mod part;
mod paths;
use super::StorageExecution;
use std::collections::BTreeMap;
use std::path::Path;

mod history;
mod policy;
mod probe;

pub(super) fn observe(execution: &StorageExecution) -> Vec<String> {
    let data = execution.request_db_path();
    let manifest = execution.request_manifest_path();
    let staging = execution.staging_root();
    let scratch = execution.phase_workspace_root();
    let volumes = [
        ("database", data.parent()),
        ("manifest", manifest.parent()),
        ("staging", Some(staging.as_path())),
        ("native", Some(scratch.as_path())),
        ("cache", Some(execution.artifact_root())),
    ];
    observations(
        &volumes,
        history::previous(execution).as_deref(),
        probe::volume,
    )
}

fn observations(
    paths: &[(&str, Option<&Path>)],
    previous: Option<&[policy::Part]>,
    probe: impl Fn(&Path) -> Option<(u64, Option<u64>)>,
) -> Vec<String> {
    let mut volumes = BTreeMap::new();
    let mut messages = Vec::new();
    for &(role, path) in paths {
        let Some((device, available)) = path.and_then(&probe) else {
            messages.extend(policy::diagnostic(role, None, None));
            continue;
        };
        let (roles, free) = volumes
            .entry((device, available.is_some()))
            .or_insert((Vec::new(), available));
        roles.push(role);
        *free = free.zip(available).map(|(a, b)| a.min(b));
    }
    for ((device, _), (roles, free)) in volumes {
        let prior = previous.and_then(|parts| policy::estimate(device, parts));
        messages.extend(policy::diagnostic(&roles.join("+"), free, prior));
    }
    messages
}

#[cfg(test)]
mod tests;
