use crate::storage::locks::{LockedFile, RootedDirectory};
use {
    crate::storage::maintenance::lifecycle::controls::initialize_publication_controls,
    crate::storage::maintenance::lifecycle::controls::PublicationFactoryScratch,
};

use super::super::super::FreshPublicationRoot;

pub(super) fn publish(anchor: &RootedDirectory, root_use: &LockedFile, incarnation: [u8; 32]) {
    let fresh = FreshPublicationRoot {
        anchor,
        root_use,
        incarnation,
    };
    let mut scratch = PublicationFactoryScratch::new();
    // Partial controls leave optional origin evidence unverified.
    let _ = initialize_publication_controls(&fresh, &mut scratch);
}
