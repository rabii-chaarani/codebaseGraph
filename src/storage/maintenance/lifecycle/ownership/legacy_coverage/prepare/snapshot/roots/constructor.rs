use super::{RootedDirectory, Roots};
use crate::storage::locks::FixedControlError as Error;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::binding::open_artifact,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::binding::require_managed,
    crate::storage::maintenance::lifecycle::ownership::ReferenceDomain,
};

impl Roots {
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) fn open(
        domain: &ReferenceDomain,
    ) -> Result<Self, Error> {
        require_managed(domain)?;
        let artifact = open_artifact(domain)?;
        let managed = RootedDirectory::open_readonly_root(
            &domain.destination_root,
            domain.scope.destination,
        )?;
        Ok(Self { artifact, managed })
    }
}
