mod constructor;

use crate::storage::locks::RootedDirectory;

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) struct Roots {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) artifact:
        RootedDirectory,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) managed:
        RootedDirectory,
}
