mod artifact;
mod gate;
mod member;

use super::super::{lock_entry, LegacySourceOwner, PreparedLegacyScope};
use super::authority::custody::Custody;
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::collection::budget::MutationGrant;

pub(super) fn open<'a>(
    prepared: &mut PreparedLegacyScope,
    owner: &'a LegacySourceOwner,
    grant: &mut MutationGrant,
) -> Result<Custody<'a>, FixedControlError> {
    let scratch = &mut prepared.captured.scratch;
    let root =
        RootedDirectory::open_fixed(&prepared.location.root, owner.binding.root, true, scratch)?;
    let (writer, _) = lock_entry(
        &prepared.location.writer,
        prepared.captured.entries[6],
        &root,
        scratch,
        grant,
    )?;
    let (gate, state) = gate::checked(&root, owner)?;
    let (artifact, artifact_use) =
        artifact::lock(&prepared.location.artifact, &owner.record, scratch)?;
    let (parent, member_name) = member::open(prepared, owner, &root)?;
    Ok(Custody {
        parent,
        artifact_use,
        _artifact: artifact,
        _state: state,
        _gate: gate,
        _writer: writer,
        root,
        member_name,
    })
}
