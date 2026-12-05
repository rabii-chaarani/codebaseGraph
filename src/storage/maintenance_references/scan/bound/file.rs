mod binding;

use crate::storage::locks::FixedFileStamp;
use std::fs::File;

pub(in crate::storage::maintenance_references::scan) struct ManifestObservation {
    pub(in crate::storage::maintenance_references::scan) file: File,
    stamp: FixedFileStamp,
}
