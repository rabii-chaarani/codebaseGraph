use super::super::super::super::{
    AdmissionError, FixedControlScratch, Kind, Path, ReservedBytes, RootOriginBinding,
};
use super::{publisher, slots, Captured, Entry};

impl Captured {
    pub(in crate::storage::maintenance::lifecycle::admission::metadata::prepare) fn observe(
        path: &Path,
        origin: &RootOriginBinding,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, AdmissionError> {
        let root = Entry::prepare(path.to_owned(), Kind::Directory, false, scratch)?;
        let root_use = Entry::prepare(path.join(".use.lock"), Kind::File, false, scratch)?;
        let cohort = Entry::prepare(path.join(".use-cohort.json"), Kind::File, false, scratch)?;
        let binding = Entry::prepare(
            path.join(".publication.binding"),
            Kind::File,
            false,
            scratch,
        )?;
        let (publisher, publisher_file) = publisher::verify(&binding, origin, read, scratch)?;
        let slots = slots::observe(path, &publisher, scratch)?;
        Ok(Self {
            root,
            root_use,
            cohort,
            binding,
            slots,
            publisher,
            _publisher_file: publisher_file,
        })
    }
    pub(in crate::storage::maintenance::lifecycle::admission::metadata::prepare) fn header(
        &self,
        origin: &RootOriginBinding,
    ) -> [u8; crate::storage::locks::COORDINATION_HEADER_BYTES] {
        crate::storage::locks::encode_coordination_incarnation(origin.incarnation)
    }
}
