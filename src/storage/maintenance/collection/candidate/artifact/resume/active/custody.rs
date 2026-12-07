mod payload;

use super::super::super::super::LeafAction;
use super::{FixedFileStamp, Resume};
use crate::storage::maintenance::collection::candidate::Work;
use std::fs::File;

impl Resume<'_> {
    pub(super) fn apply_leaf(
        self,
        file: File,
        stamp: FixedFileStamp,
        stream_stamp: FixedFileStamp,
        payload_nonce: Option<[u8; 32]>,
        action: LeafAction,
    ) -> Work {
        Work::Leaf {
            ready: self.ready,
            leaf: self.leaf,
            stamp,
            stream_stamp,
            held_file: Some(file),
            payload_nonce,
            post_rename: None,
            action,
        }
    }
}
