mod metadata;
mod resume;
mod schedule;
mod work;

use super::request::Request;
use crate::storage::maintenance::lifecycle::ownership::{ReferenceDomain, ReferenceEpoch};

pub(super) struct Role<'a> {
    pub(super) request: Request<'a>,
    pub(super) domain: &'a ReferenceDomain,
    pub(super) expected: &'a ReferenceEpoch,
}
