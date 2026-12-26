mod pin;

use super::super::super::{
    AdmissionError, BoundConfiguration, DirectLayout, Entry, FixedControlScratch, Kind,
    MaintenanceTarget, ManagedLayout, PathBuf,
};

pub(super) struct TargetParents {
    pub(super) repository: Entry,
    pub(super) state: Entry,
}

impl TargetParents {
    pub(super) fn prepare(
        target: &MaintenanceTarget,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, AdmissionError> {
        let repository = Entry::prepare(
            target.repository_root.clone(),
            Kind::Directory,
            false,
            scratch,
        )?;
        let state = Entry::prepare(target.state_root.clone(), Kind::Directory, false, scratch)?;
        Ok(Self { repository, state })
    }
}

pub(super) fn artifact_root(binding: &BoundConfiguration) -> PathBuf {
    if let Some(pair) = &binding.direct {
        DirectLayout::new(&pair.database, &pair.manifest).artifact_root_path()
    } else {
        ManagedLayout::new(&binding.storage).artifacts_root()
    }
}
