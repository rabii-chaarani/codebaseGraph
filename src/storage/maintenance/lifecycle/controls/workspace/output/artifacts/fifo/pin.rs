use super::WorkspaceOutputBinding;

/// Derive the private cleanup link name from the actual FIFO creation nonce.
pub(crate) fn workspace_fifo_pin_name(binding: &WorkspaceOutputBinding) -> [u8; 69] {
    let mut name = [0; 69];
    name[..5].copy_from_slice(b"fifo-");
    const HEX: &[u8; 16] = b"0123456789abcdef";
    for (i, byte) in binding.operation.iter().enumerate() {
        name[5 + i * 2] = HEX[(byte >> 4) as usize];
        name[6 + i * 2] = HEX[(byte & 15) as usize];
    }
    name
}
