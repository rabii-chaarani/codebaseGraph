use std::io::Cursor;

use crate::storage::locks::{FixedControlError as Error, FixedControlProblem as Problem};

use super::super::super::super::super::{ArtifactCohortRecord, CohortOrigin, ReferenceEpochRecord};

pub(super) fn verify(
    expected: &ReferenceEpochRecord,
    prepared: &mut [u8],
    read: &[u8],
) -> Result<(), Error> {
    // Recognize the two exact producer encodings. An altered JSON spelling
    // must not acquire controlled-migration or root-creation authority.
    for origin in [
        CohortOrigin::GuardedCreation,
        CohortOrigin::ControlledMigration,
    ] {
        let record = ArtifactCohortRecord {
            version: 2,
            root: expected.root,
            coordination: expected.use_lock,
            coordination_incarnation: expected.use_incarnation,
            origin,
        };
        let mut cursor = Cursor::new(&mut *prepared);
        serde_json::to_writer(&mut cursor, &record)
            .map_err(|_| Error::Invalid(Problem::InvalidRecord))?;
        let len = cursor.position() as usize;
        if len == read.len() && &prepared[..len] == read {
            return Ok(());
        }
    }
    Err(Error::Invalid(Problem::InvalidRecord))
}
