use super::super::super::request::Request;
use super::super::super::request::{Effects, Supplied};
use super::{CanonicalMutation, FixedLockedFile};

pub(super) fn root(root: &FixedLockedFile, entries: usize) -> Request<'_> {
    Request {
        supplied: Supplied {
            root: Some(root),
            selector: None,
        },
        effects: Effects {
            entries,
            reserved: true,
        },
    }
}

pub(super) fn canonical<'a>(authority: &'a CanonicalMutation<'_>, entries: usize) -> Request<'a> {
    Request {
        supplied: Supplied {
            root: Some(authority.root_use),
            selector: Some(authority.selector),
        },
        effects: Effects {
            entries,
            reserved: true,
        },
    }
}
