use super::super::super::RootedDirectory;
use super::WorkspaceParentPath;

pub(in crate::storage::maintenance::collection::candidate) fn workspace_parent(
    root: &RootedDirectory,
    path: &WorkspaceParentPath,
) -> std::io::Result<Option<RootedDirectory>> {
    let mut current = None;
    for i in 0..path.depth {
        let parent = current.as_ref().unwrap_or(root);
        let next = parent.open_directory(&path.names[i][..path.lengths[i] as usize])?;
        if Some(next.identity()) != path.identities[i] {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        current = Some(next);
    }
    Ok(current)
}
