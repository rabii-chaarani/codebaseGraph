use {
    crate::storage::maintenance::legacy::stream::protocol::frame::view::link::FrameLink,
    crate::storage::maintenance::legacy::stream::protocol::wire::checksum::finish,
    crate::storage::maintenance::legacy::stream::protocol::wire::integer::put,
};

pub(super) fn encode(
    wire: &mut [u8],
    kind: u8,
    context: [u8; 32],
    sequence: u64,
    previous: [u8; 32],
    payload: &[u8],
) -> FrameLink {
    wire.fill(0);
    wire[..8].copy_from_slice(b"CGLGFR01");
    wire[8] = kind;
    wire[16..48].copy_from_slice(&context);
    put(&mut wire[48..], sequence);
    put(&mut wire[56..], payload.len() as u64);
    wire[64..96].copy_from_slice(&previous);
    wire[96..96 + payload.len()].copy_from_slice(payload);
    finish(wire);
    FrameLink {
        sequence,
        context,
        previous,
        digest: wire[wire.len() - 32..].try_into().unwrap(),
        length: wire.len() as u64,
    }
}
