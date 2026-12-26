mod assets;
mod ci;
mod identity;
mod proposal_policy;
mod publishing;
use super::{
    crate_preflight_policy_valid, yaml_contains_string, yaml_path, yaml_step_by_id,
    yaml_step_by_name, yaml_string_set,
};
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

mod trigger;

mod conditions;
mod crate_source;

mod selection;

mod publication;
mod retry;
#[cfg(test)]
mod tests;
pub(super) fn check_release_workflow(release: &YamlValue, issues: &mut Vec<String>) {
    trigger::check(release, issues);
    identity::target(release, issues);
    identity::verified(release, issues);
    proposal_policy::action(release, issues);
    assets::recheck(release, issues);
    assets::creation(release, issues);
    conditions::check(release, issues);
    crate_source::check(release, issues);
    identity::sha(release, issues);
    proposal_policy::proposal(release, issues);
    ci::gate(release, issues);
    ci::automatic(release, issues);
    selection::check(release, issues);
    publishing::publishers(release, issues);
}
