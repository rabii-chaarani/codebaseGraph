use super::super::super::wire::{identity, seal};
use super::super::facts::{WorkspaceOriginFacts, WorkspaceOriginPhase};
use super::{
    image::{WorkspaceFrame, FRAME_BYTES},
    CHECKSUM,
};

pub(in crate::storage::maintenance::lifecycle::origin) fn encode(
    facts: WorkspaceOriginFacts,
) -> WorkspaceFrame {
    let mut bytes = [0; FRAME_BYTES];
    let binding = facts.binding;
    bytes[..8].copy_from_slice(b"CGWOUT01");
    bytes[8] = u8::from(facts.phase == WorkspaceOriginPhase::Complete);
    bytes[9] = binding.name_len;
    bytes[10] = kind(facts);
    bytes[16..48].copy_from_slice(&binding.scope.incarnation);
    bytes[48..80].copy_from_slice(&binding.operation);
    encode_identities(&mut bytes[80..208], facts);
    bytes[208..216].copy_from_slice(&facts.byte_len.to_le_bytes());
    bytes[216..248].copy_from_slice(&facts.payload_sha256);
    bytes[248..503].copy_from_slice(&binding.name);
    bytes[503] = facts.intended_name_len;
    bytes[504..759].copy_from_slice(&facts.intended_name);
    seal(&mut bytes, CHECKSUM);
    bytes
}

fn kind(facts: WorkspaceOriginFacts) -> u8 {
    if facts.fifo {
        3
    } else if facts.control {
        2
    } else {
        u8::from(facts.directory)
    }
}

fn encode_identities(bytes: &mut [u8], facts: WorkspaceOriginFacts) {
    let binding = facts.binding;
    let identities = [
        binding.scope.root,
        binding.scope.coordination,
        binding.scope.registration,
        binding.scope.publication_binding,
        binding.scope.registry,
        binding.parent,
        binding.output,
        facts.receipt,
    ];
    for (field, id) in bytes.as_chunks_mut::<16>().0.iter_mut().zip(identities) {
        identity(field, id);
    }
}
