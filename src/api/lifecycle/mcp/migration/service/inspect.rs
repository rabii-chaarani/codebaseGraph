use super::*;
pub(in crate::api::lifecycle::mcp::migration) fn inspect(
    root: &Path,
    legacy: &identity::Legacy,
) -> Result<Retirement, String> {
    let state = legacy.state_dir.join("mcp-daemon.json");
    let path = manager::path(&legacy.state_dir, &legacy.id)?;
    let mut manifest = None;
    if path.try_exists().map_err(error)? {
        let before = config::read(&path)?;
        if !manifest::Spec::new(root, legacy).matches(&before) {
            return Err(format!(
                "Refusing to unregister modified service {}",
                path.display()
            ));
        }
        manifest = Some(Change {
            path,
            before,
            after: String::new(),
        });
    }
    let plan = Retirement {
        manifest,
        state,
        id: legacy.id.clone(),
        url: legacy.url.clone(),
    };
    plan.validate_state()?;
    Ok(plan)
}

pub(super) fn unchanged(c: &Change) -> Result<(), String> {
    if config::read(&c.path)? == c.before {
        Ok(())
    } else {
        Err("Service definition changed".into())
    }
}
