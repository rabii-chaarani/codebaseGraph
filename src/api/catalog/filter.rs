use super::*;
pub fn filter_catalog(kind: &str, payload: &mut Value, group: Option<&str>) -> Result<(), String> {
    match (kind, group) {
        ("architecture-queries", Some(group)) => filter_architecture_group(payload, group),
        ("syntax", Some(language)) => {
            *payload = syntax_catalog(language)?;
            Ok(())
        }
        ("syntax", None) => Err("syntax catalog requires a language".to_string()),
        (_, Some(_)) => Err(format!("catalog {kind} does not support group filtering")),
        (_, None) => Ok(()),
    }
}
