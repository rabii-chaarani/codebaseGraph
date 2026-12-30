//! Superseded generation facts and role-scoped mutation admission. Genuine
//! publication and FINAL disposition are distinct from READY or file hashes.

mod admission_fault;
pub(crate) mod discovery;
pub(crate) mod error;
pub(crate) mod inventory;
pub(crate) mod leaf;
mod leaf_capture;
mod leaf_control;
mod leaf_hash;
mod leaf_observation;
mod leaf_source;
mod names;
mod preparation;
mod proof;
mod proof_header;
#[cfg(test)]
mod publication;

pub(crate) mod removal;
mod scope;
mod writer;

pub(crate) const GENERATION_PROOF_BYTES: usize = 4096;

#[cfg(test)]
#[path = "generations/tests/legacy_final_tests.rs"]
mod legacy_final_tests;
#[cfg(test)]
pub(crate) mod tests;

#[cfg(windows)]
const PATH_BYTES: usize = 65536;
#[cfg(not(windows))]
const PATH_BYTES: usize = 4096;

mod syntax_retirement;
pub(super) use syntax_retirement::retire_managed;
pub(crate) use syntax_retirement::PRIOR as MANAGED_PRIOR;
