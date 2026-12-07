use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::collection::candidate::LeafAction;
use crate::storage::maintenance::collection::journal::RetirementLeaf;

pub(in crate::storage::maintenance::collection::candidate::advance) struct Plan<'a> {
    pub(in crate::storage::maintenance::collection::candidate::advance) leaf: &'a RetirementLeaf,
    pub(in crate::storage::maintenance::collection::candidate::advance) stamp: &'a FixedFileStamp,
    pub(in crate::storage::maintenance::collection::candidate::advance) stream_stamp:
        &'a FixedFileStamp,
    pub(in crate::storage::maintenance::collection::candidate::advance) payload_nonce:
        Option<[u8; 32]>,
    pub(in crate::storage::maintenance::collection::candidate::advance) post_rename:
        &'a mut Option<FixedFileStamp>,
    pub(in crate::storage::maintenance::collection::candidate::advance) action: LeafAction,
}
