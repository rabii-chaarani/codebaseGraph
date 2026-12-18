use super::*;
mod manager;
mod manifest;
mod state;
#[cfg(test)]
mod tests;

pub(super) struct Retirement {
    manifest: Option<Change>,
    state: PathBuf,
    id: String,
    url: String,
}
pub(super) fn inspect(root: &Path, legacy: &identity::Legacy) -> Result<Retirement, String> {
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

impl Retirement {
    pub(super) fn change(&self) -> Option<&Change> {
        self.manifest.as_ref()
    }
    pub(super) fn retire(&self) -> Result<(), String> {
        if let Some(c) = self.change() {
            if config::read(&c.path)? != c.before {
                return Err("Service definition changed".into());
            }
            manager::unregister(&self.id, &c.path)?;
        }
        self.clear_state()?;
        if let Some(c) = self.change() {
            if config::read(&c.path)? != c.before {
                return Err("Service definition changed".into());
            }
            fs::remove_file(&c.path).map_err(error)?;
        }
        Ok(())
    }
}
