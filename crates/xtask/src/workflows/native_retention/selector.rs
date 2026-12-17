use super::*;
pub(super) fn valid(ci: &YamlValue) -> bool {
    let selector = yaml_path(ci, &["jobs", "native_retention"]).unwrap_or(&YamlValue::Null);
    let selector_steps = yaml_path(selector, &["steps"]).and_then(YamlValue::as_sequence);
    let selector_step = yaml_step_by_id(selector, "decision").unwrap_or(&YamlValue::Null);
    let selector_outputs = yaml_path(selector, &["outputs"]).unwrap_or(&YamlValue::Null);
    yaml_path(selector, &["name"]).and_then(YamlValue::as_str) == Some("native artifact retention")
        && yaml_path(selector, &["runs-on"]).and_then(YamlValue::as_str) == Some("ubuntu-latest")
        && [
            "permissions",
            "environment",
            "env",
            "needs",
            "if",
            "continue-on-error",
        ]
        .iter()
        .all(|key| selector.get(*key).is_none())
        && selector_steps.is_some_and(|steps| steps.len() == 1)
        && decision::valid(selector_step)
        && yaml_mapping_key_set(Some(selector_outputs))
            == Some(BTreeSet::from(["retain".to_string()]))
        && yaml_path(selector_outputs, &["retain"]).and_then(YamlValue::as_str)
            == Some("${{ steps.decision.outputs.retain }}")
}
