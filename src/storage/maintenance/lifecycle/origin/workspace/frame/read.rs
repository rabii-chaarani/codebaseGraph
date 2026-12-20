mod header;
mod names;

use super::super::super::wire::{field, read_identity};
use super::super::facts::{WorkspaceOriginFacts, WorkspaceOriginPhase};
use super::image::WorkspaceFrame;
use crate::storage::maintenance::lifecycle::controls::WorkspaceOutputBinding;

pub(in crate::storage::maintenance::lifecycle::origin) fn decode(
    bytes: &WorkspaceFrame,
) -> Option<WorkspaceOriginFacts> {
    let phase = header::phase(bytes)?;
    if !names::valid(bytes[10], bytes[9], bytes[248..759].try_into().unwrap()) {
        return None;
    }
    let byte_len = u64::from_le_bytes(field(bytes, 208));
    let payload_sha256 = field(bytes, 216);
    if phase == WorkspaceOriginPhase::Bound && (byte_len != 0 || payload_sha256 != [0; 32]) {
        return None;
    }
    Some(WorkspaceOriginFacts {
        directory: bytes[10] == 1,
        control: bytes[10] == 2,
        fifo: bytes[10] == 3,
        intended_name: field(bytes, 504),
        intended_name_len: bytes[503],
        binding: read_binding(bytes),
        receipt: read_identity(&bytes[192..208]),
        phase,
        byte_len,
        payload_sha256,
    })
}

fn read_binding(bytes: &WorkspaceFrame) -> WorkspaceOutputBinding {
    WorkspaceOutputBinding {
        scope: crate::storage::maintenance::lifecycle::controls::WorkspaceOriginScope {
            root: read_identity(&bytes[80..96]),
            coordination: read_identity(&bytes[96..112]),
            registration: read_identity(&bytes[112..128]),
            publication_binding: read_identity(&bytes[128..144]),
            registry: read_identity(&bytes[144..160]),
            incarnation: field(bytes, 16),
        },
        parent: read_identity(&bytes[160..176]),
        output: read_identity(&bytes[176..192]),
        operation: field(bytes, 48),
        name: field(bytes, 248),
        name_len: bytes[9],
    }
}
