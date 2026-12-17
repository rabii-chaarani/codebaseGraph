mod kind;
mod target;
use serde_json::Value;

pub(super) fn inventory(metadata: &Value) -> Result<Vec<Value>, String> {
    let members = metadata["workspace_members"]
        .as_array()
        .ok_or("missing workspace members")?;
    let mut inventory = Vec::new();
    for package in metadata["packages"].as_array().ok_or("missing packages")? {
        if !members.contains(&package["id"]) {
            continue;
        }
        let package_name = package["name"].as_str().ok_or("missing package name")?;
        for target in package["targets"].as_array().ok_or("missing targets")? {
            inventory.extend(target::entries(package_name, target)?);
        }
    }
    Ok(inventory)
}
