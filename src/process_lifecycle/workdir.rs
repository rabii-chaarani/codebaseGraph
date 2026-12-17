use super::*;
pub(super) fn create(spec: &SpawnSpec) -> Result<BuildDescriptorV2, String> {
    fs::create_dir_all(&spec.workspace).map_err(err)?;
    let build_id = random_id()?;
    let dir = spec.workspace.join(format!(".lifecycle-{build_id}"));
    create_recorded(&dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(err)?;
    }
    let lease_path = dir.join("lease");
    create_bound_private_control(&lease_path)?;
    let descriptor = BuildDescriptorV2 {
        version: 2,
        build_id,
        lifecycle_dir: dir,
        endpoint: String::new(),
        nonce: random_id()?,
        worker_pid: 0,
        guardian_pid: 0,
        proof: ContainmentProof::Pending,
    };
    Ok(descriptor)
}
fn create_recorded(dir: &Path) -> Result<(), String> {
    let fresh_lifecycle = FreshLifecycleDirectory::create(dir)?;
    if let Ok(Some(created)) =
        crate::storage::maintenance::lifecycle::controls::WorkspaceCreatedDirectory::from_lifecycle(
            &fresh_lifecycle,
        )
    {
        let _ = crate::storage::maintenance::lifecycle::origin::record_created_workspace_directory(
            &created,
        );
    }
    Ok(())
}
