mod envelope;
mod fields;
mod version;

use super::{invalid, AdmissionError, LegacyConfirmationSource, Problem};

impl LegacyConfirmationSource {
    pub(crate) fn decode_checkpoint(input: &[u8; 512]) -> Result<Self, AdmissionError> {
        if !envelope::valid_envelope(input) {
            return Err(invalid(Problem::InvalidRecord));
        }
        let version = version::decode(input)?;
        Ok(Self {
            database: fields::stamp(input, 0)?,
            manifest: fields::stamp(input, 1)?,
            caches: [fields::cache(input, 0)?, fields::cache(input, 1)?],
            pair_binding: input[208..240].try_into().unwrap(),
            version,
        })
    }
}
