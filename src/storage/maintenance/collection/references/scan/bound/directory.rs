mod binding;

use crate::storage::locks::FixedFileStamp;
use std::{fs::File, path::PathBuf};

pub(in crate::storage::maintenance::collection::references::scan) struct DirectoryObservation {
    path: PathBuf,
    file: File,
    stamp: FixedFileStamp,
}
