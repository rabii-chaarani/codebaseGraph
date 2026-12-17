use super::*;

pub(super) fn absolute(
    request: &LadybugWritePhaseRequest,
) -> Result<LadybugWritePhaseRequest, NativeError> {
    // The private guardian may launch from its own workspace. Preserve the
    // caller's database target and request identity across that boundary.
    let mut absolute_request = request.clone();
    if absolute_request.db_path.is_relative() {
        absolute_request.db_path = std::env::current_dir()?.join(&absolute_request.db_path);
    }

    Ok(absolute_request)
}
pub(super) fn registry(inherited: bool) -> Result<Option<PathBuf>, NativeError> {
    let registry_root = if inherited {
        None
    } else {
        PHASE_WORKSPACE_ROOT
            .with(|slot| slot.borrow().clone())
            .map(|root| {
                if root.is_absolute() {
                    Ok(root)
                } else {
                    std::env::current_dir().map(|cwd| cwd.join(root))
                }
            })
            .transpose()?
    };
    Ok(registry_root)
}
