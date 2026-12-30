use super::NativeSyntaxMaterializationRequest;
use crate::error::NativeError;

impl NativeSyntaxMaterializationRequest {
    pub(crate) fn validate_execution_options(&self) -> Result<(), NativeError> {
        if self.spill_chunk_mib == 0 || self.max_parallelism == 0 {
            return Err(NativeError::InvalidInput(
                "spill_chunk_mib and max_parallelism must be positive".to_string(),
            ));
        }
        Ok(())
    }
}
