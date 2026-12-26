use crate::storage::maintenance::lifecycle::generation_gate::names::directory::gen_name;
use crate::storage::maintenance::lifecycle::generation_gate::wire::field::field;

pub(super) fn read(b: &[u8; 1024]) -> Option<([u8; 128], [u8; 128])> {
    let generation = field(b, 32);
    let successor = field(b, 160);
    gen_name(&generation, b[16]).ok()?;
    gen_name(&successor, b[17]).ok()?;
    (generation != successor).then_some((generation, successor))
}
