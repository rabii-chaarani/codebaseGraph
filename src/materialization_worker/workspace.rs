use super::*;
pub(super) fn create_worker_workspace(
    options: &MaterializeOptions,
    build_id: &str,
) -> Result<(PathBuf, Option<WorkerWorkspaceOwner>), String> {
    let domain = domain(options);
    let mutation = domain
        .as_ref()
        .and_then(|domain| ReferenceMutation::begin_in_domain(domain).ok());
    let _startup = domain.as_ref().and_then(|domain| {
        crate::storage::locks::open_shared_coordination(&domain.workspace_startup_path()).ok()
    });

    let workspace = directory::allocate_path(options, build_id)?;
    let fresh = crate::storage::layout::create_fresh_reference_root(&workspace)
        .map_err(|error| error.to_string())?
        .ok_or_else(|| "worker workspace already exists".to_string())?;
    let worker_owner = match (domain.as_ref(), mutation, _startup.as_ref()) {
        (Some(domain), Some(mutation), Some(_)) => {
            owner::register(&workspace, &fresh, domain, mutation)?
        }
        _ => None,
    };
    Ok((workspace, worker_owner))
}

pub(super) fn domain(options: &MaterializeOptions) -> Option<ReferenceDomain> {
    match options.storage_root.as_ref() {
        Some(storage) => ReferenceDomain::managed(&ManagedLayout::new(storage)).ok(),
        None => options
            .db
            .as_ref()
            .zip(options.manifest.as_ref())
            .and_then(|(db, manifest)| {
                ReferenceDomain::direct(&DirectLayout::new(db, manifest)).ok()
            }),
    }
}
