use super::super::super::{AdmissionError, FixedLockedFile, MutationGrant};
use super::super::PrivateMetadataMutation;

pub(super) type Apply<'a> = dyn FnMut(&mut PrivateMetadataMutation<'_>, &mut MutationGrant) -> Result<(), AdmissionError>
    + 'a;

pub(super) struct Supplied<'a> {
    pub(super) root: Option<&'a FixedLockedFile>,
    pub(super) selector: Option<&'a FixedLockedFile>,
}

pub(super) struct Effects {
    pub(super) entries: usize,
    pub(super) reserved: bool,
}

pub(super) struct Request<'a> {
    pub(super) supplied: Supplied<'a>,
    pub(super) effects: Effects,
}

impl Request<'static> {
    pub(super) fn standalone(entries: usize, reserved: bool) -> Self {
        Self {
            supplied: Supplied {
                root: None,
                selector: None,
            },
            effects: Effects { entries, reserved },
        }
    }
}
