use crate::storage::maintenance::inspection::validation::Span;

use super::Table;
use super::{Row, SLOT};

impl Table {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn row(
        &self,
        index: usize,
    ) -> Row {
        let b = &self.bytes.as_slice()[index * SLOT..(index + 1) * SLOT];
        let u = |o| u64::from_le_bytes(b[o..o + 8].try_into().unwrap());
        Row {
            occupied: b[0] != 0,
            domain: u(1),
            hash: b[9..41].try_into().unwrap(),
            id: Span {
                start: u(41),
                end: u(49),
            },
            raw: u(57),
            declared: u(65),
            maps: u(73),
            ordinal: u(81),
            raw_kind: Span {
                start: u(89),
                end: u(97),
            },
            map_kind: Span {
                start: u(105),
                end: u(113),
            },
        }
    }
}
