use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;
use crate::storage::maintenance::lifecycle::controls::WorkspaceStartupBinding;
use std::path::Component;
use std::path::Path;

pub(in super::super) fn resolve<'p>(
    path: &'p Path,
    startup: &WorkspaceStartupBinding,
) -> Result<Option<(RootedDirectory, &'p [u8])>, NativeError> {
    let Ok(relative) = path.strip_prefix(&startup.root) else {
        return Ok(None);
    };
    let mut components = relative.components().peekable();
    let mut parent = RootedDirectory::open(&startup.root, startup.scope.root)?;
    while let Some(component) = components.next() {
        let Some(name) = filename(component) else {
            return Ok(None);
        };
        if components.peek().is_none() {
            return Ok(Some((parent, name)));
        }
        parent = parent.open_directory(name)?;
    }
    Ok(None)
}

fn filename(component: Component<'_>) -> Option<&[u8]> {
    let Component::Normal(name) = component else {
        return None;
    };
    let text = name.to_str()?;
    (text.is_ascii() && text.len() <= 255).then_some(text.as_bytes())
}
