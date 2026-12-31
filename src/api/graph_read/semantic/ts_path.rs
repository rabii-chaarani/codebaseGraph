use super::*;
pub(super) fn module(fragment: &NamedNode) -> Option<&str> {
    let path = fragment.preview.as_deref()?;
    let module = path.strip_prefix("./")?;
    if path.len() != fragment.bytes.len() || module.is_empty() || module.contains(['/', '\\', '.'])
    {
        return None;
    }
    Some(module)
}
