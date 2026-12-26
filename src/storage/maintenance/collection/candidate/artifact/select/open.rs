mod address;
mod handles;
mod inspect;

pub(super) use handles::Handles;

pub(super) struct CandidateLeaf {
    pub(super) key: [u8; 32],
    pub(super) source_kind: u8,
    pub(super) source_name: [u8; 134],
}
