mod read;

use super::super::wire::{identity, seal};
use super::{OriginFacts, FRAME};

pub(super) use read::decode;

const CHECKSUM: usize = 480;

pub(super) fn encode(facts: OriginFacts) -> [u8; FRAME] {
    let mut frame = [0; FRAME];
    frame[..8].copy_from_slice(b"CGORIG01");
    frame[8..16].copy_from_slice(&2u64.to_le_bytes());
    frame[16..24].copy_from_slice(&1u64.to_le_bytes());
    frame[24] = facts.phase.number();
    frame[25] = u8::from(facts.directory_created) | (u8::from(facts.payload_created) << 1);
    frame[32..64].copy_from_slice(&facts.scope.incarnation);
    frame[64..96].copy_from_slice(&facts.key);
    frame[96..128].copy_from_slice(&facts.operation_nonce);
    encode_identities(&mut frame[128..256], facts);
    frame[256..264].copy_from_slice(&facts.byte_len.to_le_bytes());
    frame[264..296].copy_from_slice(&facts.payload_sha256);
    if let Some(stamp) = facts.payload_stamp {
        stamp.encode_checkpoint((&mut frame[296..376]).try_into().unwrap());
    }
    frame[376..408].copy_from_slice(&facts.payload_nonce);
    seal(&mut frame, CHECKSUM);
    frame
}

fn encode_identities(bytes: &mut [u8], facts: OriginFacts) {
    let identities = [
        facts.scope.root,
        facts.scope.coordination,
        facts.scope.cohort,
        facts.scope.publication_binding,
        facts.scope.selector,
        facts.directory,
        facts.payload,
        facts.receipt,
    ];
    for (field, id) in bytes.as_chunks_mut::<16>().0.iter_mut().zip(identities) {
        identity(field, id);
    }
}
