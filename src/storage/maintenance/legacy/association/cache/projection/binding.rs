use crate::storage::locks::FixedFileStamp;
use crate::storage::maintenance::legacy::association::{
    FileSource, ManifestRecord, ValidationIssue, WitnessEvent, WitnessKey,
};
use std::fs::File;

/// Exact file and manifest observations for a single cache projection.
pub(in crate::storage::maintenance::legacy::association) struct Binding<'a> {
    pub(in crate::storage::maintenance::legacy::association) file: &'a File,
    pub(in crate::storage::maintenance::legacy::association) stamp: FixedFileStamp,
    pub(in crate::storage::maintenance::legacy::association) key: [u8; 32],
    pub(in crate::storage::maintenance::legacy::association) manifest: &'a FileSource<'a>,
    pub(in crate::storage::maintenance::legacy::association) expected: ManifestRecord,
    pub(in crate::storage::maintenance::legacy::association) repository: &'a [u8],
    pub(in crate::storage::maintenance::legacy::association) label: &'a [u8],
}

pub(in crate::storage::maintenance::legacy::association) struct Rows<'a> {
    pub(in crate::storage::maintenance::legacy::association) ordinal: &'a mut u64,
    pub(in crate::storage::maintenance::legacy::association) emit:
        &'a mut dyn FnMut(WitnessEvent<WitnessKey>) -> Result<(), ValidationIssue>,
}

mod physical;
