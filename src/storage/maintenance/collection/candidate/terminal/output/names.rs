mod matching;
mod metadata;

use crate::storage::maintenance::collection::candidate::key::encode_key;
pub(super) use matching::{workspace_control_present, workspace_file_matches};
pub(super) use metadata::workspace_registered_metadata;

pub(super) fn workspace_tombstone(operation: [u8; 32]) -> [u8; 73] {
    let mut name = [0; 73];
    name[..9].copy_from_slice(b".retired-");
    name[9..].copy_from_slice(&encode_key(&operation));
    name
}
