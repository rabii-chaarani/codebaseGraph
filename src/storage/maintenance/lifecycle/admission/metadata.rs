mod acquire;
mod effects;
mod prepare;
mod read;
mod state;
mod update;
mod view;

pub(crate) use acquire::entrypoints::{
    with_private_metadata, with_reserved_canonical_private_metadata,
    with_reserved_private_metadata, with_reserved_private_metadata_owned_root,
};
pub(crate) use effects::PrivateMetadataMutation;
#[cfg(test)]
pub(crate) use effects::METADATA_WRITE_CUT;
pub(crate) use prepare::{prepare_private_metadata, prepare_private_metadata_boxed};
pub(crate) use state::PreparedPrivateMetadata;
pub(crate) use update::{
    prepare_metadata_control, prepare_metadata_recovery, PreparedControlUpdate,
};
