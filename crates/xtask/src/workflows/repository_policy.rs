use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

mod checkout;
mod job;
mod policy;
mod purpose;
use job::job_valid;
#[cfg(test)]
mod tests;
pub(crate) fn ci_repository_policy_valid(ci: &YamlValue) -> bool {
    let job = yaml_path(ci, &["jobs", "repository-policy"]).unwrap_or(&YamlValue::Null);
    let purpose = yaml_step_by_id(job, "purpose").unwrap_or(&YamlValue::Null);
    let checkout = yaml_step_by_name(job, "Check out tested source").unwrap_or(&YamlValue::Null);
    let policy =
        yaml_step_by_name(job, "Check repository release policy").unwrap_or(&YamlValue::Null);
    let regression = yaml_step_by_name(job, "Check classifier and workflow regressions")
        .unwrap_or(&YamlValue::Null);
    let regression_valid = yaml_path(regression, &["run"]).and_then(YamlValue::as_str)
        == Some("cargo test -p xtask --locked")
        && regression.get("if").is_none();
    job_valid(job)
        && purpose::valid(purpose)
        && checkout::valid(checkout)
        && policy::valid(policy)
        && regression_valid
}
