use super::super::{invalid, AdmissionError, Problem};
use super::state::PreparedPrivateMetadata;

impl PreparedPrivateMetadata {
    /// Offslot bounded advisory read of this exact captured metadata stream.
    /// Callers reprepare after any write; no path/handle/authority is exported.
    pub(crate) fn read_stream_exact(
        &self,
        offset: u64,
        out: &mut [u8],
    ) -> Result<(), AdmissionError> {
        if out.len() > 4096
            || offset
                .checked_add(out.len() as u64)
                .is_none_or(|end| end > self.stream.stamp.unwrap().len())
        {
            return Err(invalid(Problem::InvalidRecord));
        }
        let stamp = self
            .stream
            .stamp
            .ok_or_else(|| invalid(Problem::InvalidRecord))?;
        stamp.recheck(&self.stream_file)?;
        crate::storage::locks::read_fixed_range(&self.stream_file, offset, out)?;
        stamp.recheck(&self.stream_file)
    }
}
