use crate::storage::locks::RootedDirectory;
use std::fs::File;

/// The actual opened source pair and the pinned artifact directory supplied by
/// a fresh caller. A parked caller instead rechecks the existing handles.
pub(crate) type SourceFiles = (File, File, RootedDirectory);
