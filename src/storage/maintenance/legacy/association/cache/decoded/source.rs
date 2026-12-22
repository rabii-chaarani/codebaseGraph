use super::*;
pub(super) trait ReadAt {
    fn read_logical(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue>;
}
impl<T> ByteSource for View<'_, T>
where
    Self: ReadAt,
{
    fn artifact_version(&self) -> u64 {
        crate::artifact_store::Format::Current as u64
    }
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&self, at: u64, out: &mut [u8]) -> Result<usize, ValidationIssue> {
        if (self.cancel)() {
            return Err(ValidationIssue::Cancelled);
        }
        let len = out.len().min(self.len.saturating_sub(at) as usize);
        self.read_logical(at, &mut out[..len])
    }
}
