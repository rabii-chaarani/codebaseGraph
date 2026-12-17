use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use crate::workflows::yaml_string_set;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

mod assets;
mod checkouts;
mod consumers;
mod dependencies;
mod download;
mod finalize;
mod job;
mod outputs;
mod preflight;
mod publication;
mod publisher;
mod report;
mod script;
#[cfg(test)]
mod tests;
pub(crate) fn crate_preflight_policy_valid(release: &YamlValue) -> bool {
    let job = yaml_path(release, &["jobs", "crate-preflight"]).unwrap_or(&YamlValue::Null);
    admission(job) && consumers::valid(release)
}
fn admission(job: &YamlValue) -> bool {
    let preflight = yaml_step_by_id(job, "preflight").unwrap_or(&YamlValue::Null);
    job::valid(job)
        && outputs::valid(job)
        && checkouts::valid(job)
        && preflight::valid(preflight)
        && report::valid(job)
}
