use super::Table;
use super::{Row, SLOT};

impl Table {
    pub(in crate::storage::maintenance::inspection::validation::join::raw) fn put(
        &mut self,
        index: usize,
        r: Row,
    ) {
        let b = &mut self.bytes.as_mut_slice()[index * SLOT..(index + 1) * SLOT];
        b.fill(0);
        // Insert/replace only. There is no single-slot deletion operation that
        // could invalidate first-empty termination of an open-address probe.
        b[0] = 1;
        b[9..41].copy_from_slice(&r.hash);
        for (o, v) in [
            (1, r.domain),
            (41, r.id.start),
            (49, r.id.end),
            (57, r.raw),
            (65, r.declared),
            (73, r.maps),
            (81, r.ordinal),
            (89, r.raw_kind.start),
            (97, r.raw_kind.end),
            (105, r.map_kind.start),
            (113, r.map_kind.end),
        ] {
            b[o..o + 8].copy_from_slice(&v.to_le_bytes());
        }
    }
}
