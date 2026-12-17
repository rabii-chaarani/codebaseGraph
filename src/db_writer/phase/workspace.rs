use super::*;
pub(super) fn create(parent: &Path, sequence: u64) -> Result<Option<Location>, NativeError> {
    let workspace = parent.join(format!("phase-{}-{sequence}", std::process::id()));
    let parent_scope =
        PHASE_PARENT_RUN.with(|slot| slot.borrow().as_ref().map(|parent| parent.retain()));

    register::create(&workspace, parent_scope)
}
