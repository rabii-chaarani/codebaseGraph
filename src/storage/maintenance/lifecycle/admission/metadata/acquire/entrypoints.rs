mod composed;

use super::request::Request;

pub(crate) use composed::{
    with_reserved_canonical_private_metadata, with_reserved_private_metadata_owned_root,
};

use super::super::PreparedPrivateMetadata;
use super::{enter::with_metadata, AdmissionError, Apply, MutationGrant};

pub(crate) fn with_private_metadata(
    prepared: &mut PreparedPrivateMetadata,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut Apply<'_>,
) -> Result<(), AdmissionError> {
    with_metadata(
        prepared,
        Request::standalone(effect_entries, false),
        grant,
        apply,
    )
}

/// The caller already reserved its effects. Metadata admission observations still spend entries.
pub(crate) fn with_reserved_private_metadata(
    prepared: &mut PreparedPrivateMetadata,
    grant: &mut MutationGrant,
    effect_entries: usize,
    apply: &mut Apply<'_>,
) -> Result<(), AdmissionError> {
    with_metadata(
        prepared,
        Request::standalone(effect_entries, true),
        grant,
        apply,
    )
}
