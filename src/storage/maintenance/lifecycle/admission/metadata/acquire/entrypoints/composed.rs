use super::super::super::super::{invalid, CanonicalMutation, FixedLockedFile, Problem};
mod schema;

use super::{with_metadata, AdmissionError, Apply, MutationGrant, PreparedPrivateMetadata};

/// Compose under the caller's actual exclusive root lease.
pub(crate) fn with_reserved_private_metadata_owned_root(
    prepared: &mut PreparedPrivateMetadata,
    root_use: &FixedLockedFile,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut Apply<'_>,
) -> Result<(), AdmissionError> {
    with_metadata(
        prepared,
        schema::root(root_use, effect_entries),
        grant,
        apply,
    )
}

/// Compose under the canonical callback's actual exclusive root and selector leases.
pub(crate) fn with_reserved_canonical_private_metadata(
    prepared: &mut PreparedPrivateMetadata,
    authority: &CanonicalMutation<'_>,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut Apply<'_>,
) -> Result<(), AdmissionError> {
    if prepared.origin != authority.origin {
        return Err(invalid(Problem::Changed));
    }
    with_metadata(
        prepared,
        schema::canonical(authority, effect_entries),
        grant,
        apply,
    )
}
