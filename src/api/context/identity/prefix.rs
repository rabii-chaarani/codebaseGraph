use super::*;
pub(super) fn split(absolute: &Path) -> (PathBuf, Vec<Component<'_>>) {
    let mut existing = PathBuf::new();
    let mut unresolved = Vec::new();
    let mut peeling = false;
    for component in absolute.components() {
        if peeling {
            unresolved.push(component);
            continue;
        }
        match component {
            Component::Prefix(prefix) => existing.push(prefix.as_os_str()),
            Component::RootDir => existing.push(Path::new(std::path::MAIN_SEPARATOR_STR)),
            Component::CurDir => {}
            Component::Normal(_) | Component::ParentDir => {
                let mut candidate = existing.clone();
                candidate.push(component.as_os_str());
                if candidate.exists() {
                    existing = candidate;
                } else {
                    peeling = true;
                    unresolved.push(component);
                }
            }
        }
    }
    (existing, unresolved)
}
