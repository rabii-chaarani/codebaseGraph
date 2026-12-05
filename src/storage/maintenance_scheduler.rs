//! Joined advisory maintenance driver. Drivers share one lifetime account.

mod admission;
mod cancellation;
mod coalescing;
mod control;
mod driver;
mod handle;
mod mailbox;
mod report;
mod runtime;
mod shared;
mod worker;

pub(crate) use admission::MaintenanceAdmission;
pub(crate) use cancellation::Cancellation;
pub(crate) use driver::MaintenanceDriver;
pub(crate) use handle::MaintenanceHandle;
pub(crate) use report::{
    AttemptOutcome, AttemptRecord, DriverError, DriverLiveness, DriverSnapshot, RequestDisposition,
    TargetBinding, Trigger,
};
pub(crate) use runtime::MaintenanceRuntime;
pub(crate) use worker::LegacyQuiescenceConfirmation;

#[cfg(test)]
#[path = "maintenance_scheduler/tests/confirmation.rs"]
mod confirmation;
#[cfg(test)]
pub(crate) use confirmation::with_claimed_legacy_confirmation;

#[cfg(test)]
mod tests;

#[cfg(test)]
#[path = "maintenance_scheduler/tests/spawn_failure_test.rs"]
mod spawn_failure_test;

#[cfg(test)]
#[path = "maintenance_scheduler/tests/independent_review_probes.rs"]
mod independent_review_probes;

#[cfg(test)]
#[path = "maintenance_scheduler/tests/allocation_boundary_test.rs"]
pub(crate) mod allocation_boundary_test;

#[cfg(test)]
#[path = "maintenance_scheduler/tests/panic_payload_probe.rs"]
mod panic_payload_probe;
