//! Bounded advisory projections of fixed control files.
mod binding;
mod config;
mod decode;
mod failure;
mod fingerprint;
mod reader;

pub(in crate::storage) use self::binding::path_charge;
pub(crate) use self::binding::{project_binding, BoundConfiguration};
pub(crate) use self::config::{project_config, ConfigField, ConfigProjection, ScalarProjection};
pub(crate) use self::failure::ProjectionFailure;

#[cfg(test)]
mod tests;
