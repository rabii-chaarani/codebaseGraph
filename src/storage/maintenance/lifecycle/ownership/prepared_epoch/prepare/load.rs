use crate::storage::locks::{FixedControlError as Error, FixedControlScratch};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::ReservedBytes,
};

use super::super::super::canonical_epoch::prepare::prepare_canonical_epoch_frame;
use super::{budget, control_paths::ControlPaths, PreparedEpoch, ReferenceDomain, ReferenceEpoch};

impl PreparedEpoch {
    pub(in crate::storage) fn prepare(
        domain: &ReferenceDomain,
        expected: &ReferenceEpoch,
        memory: &CleanupMemory,
        read: &mut ReservedBytes,
        scratch: &mut FixedControlScratch,
    ) -> Result<Self, Error> {
        let paths = budget::reserve_paths(domain, expected, memory)?;
        let domain = domain.clone();
        let controls = ControlPaths::new(&domain);
        let mut images = budget::reserve_images(memory)?;
        let frame = prepare_canonical_epoch_frame(
            controls.borrow(&domain),
            expected,
            &mut images,
            read,
            scratch,
        )?;
        let (cohort, header) = (frame.cohort, frame.coordination_header);
        Ok(Self {
            domain,
            expected: expected.clone(),
            controls,
            images,
            cohort,
            header,
            _paths: paths,
        })
    }
}
