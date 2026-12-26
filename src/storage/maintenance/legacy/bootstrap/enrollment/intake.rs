mod prepare;
pub(crate) mod request;

use super::{custody::Custody, permission::Permission, settlement::facts::Accepted};
pub(super) use prepare::prepare;
pub(crate) use request::Request;

pub(super) struct Ready<'a> {
    pub(super) permission: Permission<'a>,
    pub(super) custody: Custody,
    pub(super) accepted: Accepted,
}
