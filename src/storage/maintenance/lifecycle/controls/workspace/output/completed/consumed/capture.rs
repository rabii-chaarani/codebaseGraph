use super::*;
impl JsonInput {
    pub(crate) fn from_completed(output: &WorkspaceCompletedOutput) -> Self {
        Self {
            binding: output.origin_binding(),
            len: output.len(),
            digest: output.digest(),
        }
    }

    pub(crate) fn name(&self) -> &[u8] {
        &self.binding.name[..self.binding.name_len as usize]
    }
}
