//! Actual producer origin for artifact payloads and admitted workspace outputs.
//! Origin is independent of loader usability, reachability, and deletion authority.
mod artifact;
mod wire;
mod workspace;

pub(crate) use artifact::*;
pub(crate) use workspace::*;

#[cfg(test)]
#[path = "origin/tests/workspace_origin_tests.rs"]
mod workspace_origin_tests;
