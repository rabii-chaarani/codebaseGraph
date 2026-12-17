use super::*;
pub(super) fn write_phase_request_owned(
    request: &LadybugWritePhaseRequest,
    registry_root: Option<&Path>,
) -> Result<(PathBuf, Option<PhaseWorkspaceOwner>), NativeError> {
    let parent = parent::prepare(request, registry_root)?;
    for _ in 0..16 {
        let sequence = PHASE_SEQUENCE.fetch_add(1, Ordering::Relaxed);
        let location = if registry_root.is_some() {
            workspace::create(parent, sequence)?
        } else {
            Some(local(parent, sequence))
        };
        let Some(Location { path, owner }) = location else {
            continue;
        };
        if output::create(&path, request, owner.is_some())? {
            return Ok((path, owner));
        }
    }
    Err(NativeError::InvalidInput(
        "could not allocate a unique Ladybug phase request path".to_string(),
    ))
}

pub(super) fn local(parent: &Path, sequence: u64) -> Location {
    let path = parent.join(format!(
        ".ladybug-phase-{}-{sequence}.json",
        std::process::id()
    ));
    Location { path, owner: None }
}
