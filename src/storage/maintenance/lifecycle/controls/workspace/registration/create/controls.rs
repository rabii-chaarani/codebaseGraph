use super::super::WorkspaceStartupBinding;
use super::{parent, NativeError, ParentRunScope, ReferenceDomain};
use crate::storage::maintenance::lifecycle::ownership::FreshWorkspacePublisher;
use std::path::Path;

mod assets;
mod binding;
mod publish;

pub(super) fn finish(
    created: &FreshWorkspacePublisher,
    root: &Path,
    domain: &ReferenceDomain,
    kind: u8,
    parent_scope: Option<&ParentRunScope>,
) -> Result<WorkspaceStartupBinding, NativeError> {
    let assets = assets::create(&created.anchor, root, created.nonce, kind)?;
    let parent_record = parent::record(&created.anchor, parent_scope)?;
    let scope = binding::assemble(created, domain, kind, &assets, parent_record)?;
    let scope_file = publish::records(&created.anchor, domain, &scope)?;
    Ok(WorkspaceStartupBinding::new(
        root, domain, scope, scope_file,
    ))
}
