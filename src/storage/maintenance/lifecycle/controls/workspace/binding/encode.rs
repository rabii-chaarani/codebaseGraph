use super::{links, WorkspaceBinding};
use {
    crate::storage::maintenance::lifecycle::controls::finish,
    crate::storage::maintenance::lifecycle::controls::identity_into,
};

impl WorkspaceBinding {
    pub(in super::super::super) fn encode(self) -> [u8; 512] {
        let mut bytes = [0; 512];
        bytes[..8].copy_from_slice(b"CGWSCP01");
        bytes[8] = self.kind;
        fixed_fields(&mut bytes, &self);
        links::write(&mut bytes, &self);
        finish(&mut bytes);
        bytes
    }
}

fn fixed_fields(bytes: &mut [u8; 512], binding: &WorkspaceBinding) {
    let identities = [
        binding.root,
        binding.owner,
        binding.registry,
        binding.parent_root,
        binding.parent_coordination,
        binding.parent_cohort,
        binding.publication_binding,
    ];
    for (field, identity) in bytes[16..128]
        .as_chunks_mut::<16>()
        .0
        .iter_mut()
        .zip(identities)
    {
        identity_into(field, identity);
    }
    bytes[128..160].copy_from_slice(&binding.nonce);
    bytes[160..192].copy_from_slice(&binding.parent_nonce);
    identity_into(&mut bytes[192..208], binding.writers);
    identity_into(&mut bytes[208..224], binding.origins);
    identity_into(&mut bytes[240..256], binding.startup_gate);
    bytes[352..384].copy_from_slice(&binding.origins_nonce);
}
