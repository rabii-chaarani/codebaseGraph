use crate::storage::maintenance::lifecycle::generation_gate::gate::state::GateState;
use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;
use crate::storage::maintenance::lifecycle::generation_gate::wire::identity::decode::id_get;

mod header;

impl GateState {
    pub(in crate::storage::maintenance::lifecycle::generation_gate) fn decode(
        b: &[u8],
    ) -> Option<Self> {
        if !header::valid(b) {
            return None;
        }
        match b[8] {
            0 if b[9..224].iter().all(|v| *v == 0) => Some(Self::Idle),
            1 => {
                let generation = field(b, 16);
                gen_name(&generation, b[9]).ok()?;
                Some(Self::Removing {
                    generation,
                    len: b[9],
                    directory: id_get(&b[144..160]),
                    origin: id_get(&b[160..176]),
                    final_record: id_get(&b[176..192]),
                    proof_digest: field(b, 192),
                })
            }
            _ => None,
        }
    }
}
