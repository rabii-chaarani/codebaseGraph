use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::encode::id_put;
use crate::storage::maintenance::lifecycle::generation_gate::wire::seal::write::write as seal_write;

impl GateState {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn encode(self) -> [u8; 256] {
        let mut b = [0; 256];
        b[..8].copy_from_slice(b"CGGRMV01");
        if let Self::Removing {
            generation,
            len,
            directory,
            origin,
            final_record,
            proof_digest,
        } = self
        {
            b[8] = 1;
            b[9] = len;
            b[16..144].copy_from_slice(&generation);
            id_put(&mut b[144..160], directory);
            id_put(&mut b[160..176], origin);
            id_put(&mut b[176..192], final_record);
            b[192..224].copy_from_slice(&proof_digest);
        }
        seal_write(&mut b);
        b
    }
}
