mod open;
mod read;
mod wire;

use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::lifecycle::origin::WorkspaceOriginFacts;
use std::fs::File;

pub(super) use wire::{decode, nonce};

pub(super) struct Receipt {
    file: File,
    stamp: FixedFileStamp,
}

pub(super) struct Snapshot<'a> {
    pub(super) origin: WorkspaceOriginFacts,
    pub(super) stamp: FixedFileStamp,
    pub(super) nonce: [u8; 32],
    pub(super) prefix: &'a [u8],
    pub(super) tail: &'a [u8],
}

impl Snapshot<'_> {
    pub(super) fn length(&self) -> u64 {
        (self.prefix.len() + self.tail.len()) as u64
    }
}
