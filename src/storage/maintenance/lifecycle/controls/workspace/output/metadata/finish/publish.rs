use super::{
    io, namespace, FreshLifecycleFile, Path, WorkspaceControlPublication, WorkspaceCreatedControl,
};

pub(super) fn tracked(
    control: WorkspaceCreatedControl,
    destination: Option<&Path>,
) -> io::Result<Option<WorkspaceControlPublication>> {
    let _parent = namespace::verify(&control, destination)?;
    control.fresh.file().sync_all()?;
    let fact = control.publication()?;
    let WorkspaceCreatedControl { fresh, scope, .. } = control;
    rename(fresh, destination)?;
    drop(scope);
    Ok(fact)
}

pub(super) fn rename(fresh: FreshLifecycleFile, destination: Option<&Path>) -> io::Result<()> {
    let source = fresh.path().to_owned();
    drop(fresh);
    if let Some(path) = destination {
        std::fs::rename(source, path)?;
    }
    Ok(())
}
