use super::super::{NativeError, ReferenceDomain};
use super::assets::Assets;
use crate::storage::locks::{path_identity, FileIdentity};
use crate::storage::maintenance::lifecycle::controls::WorkspaceBinding;
use crate::storage::maintenance::lifecycle::ownership::FreshWorkspacePublisher;

pub(super) fn assemble(
    created: &FreshWorkspacePublisher,
    domain: &ReferenceDomain,
    kind: u8,
    assets: &Assets,
    parent_record: Option<FileIdentity>,
) -> Result<WorkspaceBinding, NativeError> {
    Ok(WorkspaceBinding {
        root: created.anchor.identity(),
        owner: created.owner,
        registry: created.registry,
        parent_root: created.parent_root,
        parent_coordination: created.parent_coordination,
        parent_cohort: created.parent_cohort,
        publication_binding: created.publication_binding,
        nonce: created.nonce,
        parent_nonce: created.parent_nonce,
        kind,
        writers: assets.writers.identity()?,
        origins: assets.origins.identity(),
        parent_record,
        startup_gate: path_identity(&domain.workspace_startup_path())?,
        created_directories: assets.created_directories,
        origins_nonce: assets.origins_nonce,
    })
}
