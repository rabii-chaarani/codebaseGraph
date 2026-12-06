use crate::storage::maintenance::legacy::association::{
    FileIdentity, LegacyAssociationPreparation, MemoryReservation, Span, Stage,
};

use super::{stamps::Stamps, Inputs};

type Bound = (FileIdentity, Stamps, MemoryReservation);

pub(super) fn job(
    input: Inputs<'_>,
    (repository_identity, stamps, floor): Bound,
) -> LegacyAssociationPreparation {
    LegacyAssociationPreparation {
        database: input.database,
        manifest: input.manifest,
        artifact_root: input.artifact_root,
        backup: None,
        artifact_root_path: input.artifact_root_path.to_owned(),
        repository: input.repository_root.to_owned(),
        repository_identity,
        expected: input.source_epoch,
        database_stamp: stamps.database,
        manifest_stamp: stamps.manifest,
        files: Span::default(),
        cursor: None,
        stage: Stage::Catalog,
        database_sha256: [0; 32],
        manifest_sha256: [0; 32],
        certificate: [0; 32],
        pending: None,
        resume_validation: false,
        closed_source_authorized: false,
        cache_count: 0,
        cache_loader_usable: true,
        _floor: floor,
    }
}
