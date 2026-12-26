mod open;
mod rows;

use crate::storage::locks::FileIdentity;
pub(super) use rows::known_payload_count;

pub(super) struct Repository<'a> {
    pub(super) name: &'a [u8],
    pub(super) label: &'a [u8],
    pub(super) id: FileIdentity,
}
