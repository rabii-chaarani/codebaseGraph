use crate::storage::maintenance::lifecycle::admission::{BoundConfiguration, Entry};

mod configuration;
mod recheck;
mod workspace;

pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) struct Observation<'a>
{
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) repository:
        &'a Entry,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) state: &'a Entry,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) binding:
        &'a BoundConfiguration,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) publisher_binding:
        &'a Entry,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) worker_state:
        &'a Entry,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) locks:
        &'a [Option<Entry>; 10],
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) workers:
        &'a Entry,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) phases: &'a Entry,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) direct: bool,
    pub(in crate::storage::maintenance::lifecycle::admission::canonical::acquire) directory_scratch:
        &'a mut [u8; 4096],
}
