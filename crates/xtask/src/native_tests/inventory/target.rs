use super::kind::cohort;
use serde_json::{json, Value};

pub(super) fn entries(package_name: &str, target: &Value) -> Result<Vec<Value>, String> {
    let mut inventory = Vec::new();
    let name = target["name"].as_str().ok_or("missing target name")?;
    for kind in target["kind"].as_array().ok_or("missing target kind")? {
        let kind = kind.as_str().ok_or("invalid target kind")?;
        let mut kinds = Vec::new();
        if target["test"] == true {
            kinds.push(kind);
        }
        if target["doctest"] == true {
            kinds.push("doctest");
        }
        for kind in kinds {
            if let Some(cohort) = cohort(package_name, kind, name) {
                inventory.push(json!({"package":package_name,"target":name,
                            "kind":kind,"cohort":cohort.name()}));
            }
        }
    }
    Ok(inventory)
}
