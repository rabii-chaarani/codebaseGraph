use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::write::write as seal_write;

impl GateBinding {
    pub(in crate::storage) fn encode(self) -> [u8; 512] {
        let mut b = [0; 512];
        b[..8].copy_from_slice(b"CGGGATE1");
        b[8..16].copy_from_slice(&1u64.to_le_bytes());
        for (o, id) in [
            (16, self.managed),
            (32, self.gate),
            (48, self.data[0]),
            (64, self.data[1]),
            (80, self.selector),
            (96, self.binding),
            (112, self.parent.root),
            (128, self.parent.coordination),
            (144, self.parent.cohort),
            (160, self.parent.publication_binding),
            (240, self.generations),
            (256, self.writer),
        ] {
            id_put(&mut b[o..o + 16], id);
        }
        b[176..208].copy_from_slice(&self.parent.incarnation);
        b[208..240].copy_from_slice(&self.nonce);
        seal_write(&mut b);
        b
    }
}
