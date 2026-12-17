use super::*;
pub fn install_repository(repository_root: &Path) -> Result<InstallOutcome, String> {
    let repository_root = root::resolve(repository_root)?;
    let bundle_root = repository_root.join(DEFAULT_BUNDLE_PATH);
    let bundle_already_exists = bundle_root.exists();
    bundle::prepare(&repository_root, &bundle_root, bundle_already_exists)?;
    root::initialize_memory(&bundle_root)?;
    let store = ProjectionStore::new(&repository_root);
    let state_root = store.state_root();
    let already_initialized = state_root.is_dir();
    store
        .initialize()
        .map_err(|_| "the .kwiki state directory could not be initialized".to_string())?;
    install_instruction_blocks(&repository_root)?;

    Ok(outcome(
        state_root,
        bundle_root,
        already_initialized && bundle_already_exists,
    ))
}
fn outcome(state_root: PathBuf, bundle_root: PathBuf, initialized: bool) -> InstallOutcome {
    if initialized {
        InstallOutcome::AlreadyInitialized {
            state_root,
            bundle_root,
        }
    } else {
        InstallOutcome::Initialized {
            state_root,
            bundle_root,
        }
    }
}
