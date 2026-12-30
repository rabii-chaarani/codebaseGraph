//! Advisory cleanup cursor, maintenance worker, and reporting entry points.

pub(crate) mod collection;
pub(crate) mod inspection;
pub(crate) mod legacy;
pub(crate) mod lifecycle;

mod client;
mod confirmation_source;
mod controller;
mod cursor;
mod file_reads;
mod observer;
mod preparation;
mod projection;
mod startup;
mod target;
mod time;

use super::atomic::missing_as_none;
pub(crate) use client::MaintenanceClient;
pub(crate) use cursor::{CursorAddress, MaintenanceCursor, WorkCategory, CURSOR_BYTES};
pub(crate) use projection::MaintenanceProjection;
pub(crate) use startup::start_controller;
pub(crate) use target::AccountedMaintenanceTarget;

/// Cleanup has its own aggregate requested-layout ceiling, below the normal
/// native worker budget. It is shared by target copies, reports and candidates.
pub(crate) const MAINTENANCE_MEMORY_BYTES: usize = 8 * 1024 * 1024;

#[cfg(test)]
mod test_support;
#[cfg(test)]
pub(crate) use test_support::observe_bytes_for_test;
#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) mod historical;
#[cfg(test)]
mod wire;

pub(crate) use lifecycle::generations::MANAGED_PRIOR;
pub(crate) use lifecycle::syntax_retirement::{retire_syntax_legacy, retirement_started};
