use super::*;
pub(crate) fn yaml_step_by_id<'a>(job: &'a YamlValue, id: &str) -> Option<&'a YamlValue> {
    yaml_path(job, &["steps"])?
        .as_sequence()?
        .iter()
        .find(|step| yaml_path(step, &["id"]).and_then(YamlValue::as_str) == Some(id))
}

pub(crate) fn yaml_step_by_name<'a>(job: &'a YamlValue, name: &str) -> Option<&'a YamlValue> {
    yaml_path(job, &["steps"])?
        .as_sequence()?
        .iter()
        .find(|step| yaml_path(step, &["name"]).and_then(YamlValue::as_str) == Some(name))
}
