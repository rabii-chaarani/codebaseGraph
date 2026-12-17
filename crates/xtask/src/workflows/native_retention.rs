use crate::native_target::NATIVE_TARGETS;
use crate::workflows::yaml_mapping_key_set;
use crate::workflows::yaml_path;
use crate::workflows::yaml_step_by_id;
use crate::workflows::yaml_step_by_name;
use crate::workflows::yaml_string_set;
use std::collections::BTreeSet;
use yaml_serde::Value as YamlValue;

mod arguments;
mod caller;
mod decision;
mod diagnostics;
mod inputs;
mod matrix;
mod required;
mod selector;
#[cfg(test)]
mod tests;
mod upload;
mod verification;
pub(crate) fn native_retention_policy_valid(ci: &YamlValue, native: &YamlValue) -> bool {
    selector::valid(ci)
        && caller::valid(ci)
        && inputs::valid(native)
        && upload::valid(native)
        && diagnostics::valid(native)
        && required::valid(ci)
}
