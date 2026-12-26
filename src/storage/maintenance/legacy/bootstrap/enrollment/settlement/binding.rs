mod names;

use super::controls::SourceControls;
use crate::storage::locks::{FixedControlError, FixedControlKind as Kind, FixedFileStamp};
use crate::storage::maintenance::legacy::bootstrap::PreparedLegacyScope;
use crate::storage::maintenance::legacy::guard::Binding;

pub(super) fn current(
    prepared: &PreparedLegacyScope,
    controls: &SourceControls<'_>,
) -> Result<Binding, FixedControlError> {
    let mut binding = Binding {
        kind: prepared.location.kind,
        root: controls.root.identity(),
        gate: FixedFileStamp::capture(controls.gate, Kind::File)?.identity(),
        state: FixedFileStamp::capture(controls.state, Kind::File)?.identity(),
        owner: FixedFileStamp::capture(controls.owner, Kind::File)?.identity(),
        nonce: prepared.captured.nonce,
        owner_nonce: prepared.captured.owner_nonce,
        key: prepared.location.key,
        database: [0; 256],
        database_len: 0,
        cache: [0; 256],
        cache_len: 0,
        repository: FixedFileStamp::capture(controls.repository, Kind::Directory)?.identity(),
    };
    names::encode(
        &mut binding,
        &prepared.location.database,
        &prepared.location.artifact,
    )?;
    Ok(binding)
}
