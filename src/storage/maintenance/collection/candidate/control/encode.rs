use super::{Control, CONTROL_BYTES};

impl Control {
    pub(in crate::storage::maintenance::collection::candidate) fn encode(
        &self,
    ) -> [u8; CONTROL_BYTES] {
        let mut b = [0; CONTROL_BYTES];
        b[..8].copy_from_slice(b"CGCAND01");
        if let Some(leaf) = self.leaf {
            b[8..520].copy_from_slice(&leaf.encode());
        }
        b[520..].copy_from_slice(&self.cursor.encode());
        b
    }
}
