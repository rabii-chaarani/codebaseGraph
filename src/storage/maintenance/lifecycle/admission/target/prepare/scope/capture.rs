mod coordination;

use super::super::super::super::{
    open_fixed_control, AdmissionError, Entry, FixedControlScratch, Kind, PathBuf,
};
use super::TargetScope;

impl TargetScope {
    pub(in crate::storage::maintenance::lifecycle::admission::target::prepare) fn capture(
        root_path: PathBuf,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, AdmissionError> {
        let root = Entry::prepare(root_path, Kind::Directory, false, scratch)?;
        let root_file = open_fixed_control(&root.path, Kind::Directory, false, scratch)?;
        root.stamp.unwrap().recheck(&root_file)?;
        let coordination = Entry::prepare(root.path.join(".use.lock"), Kind::File, true, scratch)?;
        let coordination_file = coordination::open(&coordination, scratch)?;
        let (legacy, nonce) = coordination::nonce(coordination_file.as_ref())?;
        Ok(Self {
            root,
            root_file,
            coordination,
            coordination_file,
            legacy,
            nonce,
        })
    }
}
