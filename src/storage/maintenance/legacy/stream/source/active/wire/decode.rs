use crate::storage::locks::{FileIdentity, FixedControlError, FixedControlProblem, FixedFileStamp};
use crate::storage::maintenance::legacy::stream::source::active::ActiveSourceSnapshot;
use {
    crate::storage::maintenance::legacy::stream::protocol::wire::checksum::checked,
    crate::storage::maintenance::legacy::stream::protocol::wire::integer::num,
};

impl ActiveSourceSnapshot {
    pub(in crate::storage::maintenance::legacy::stream::source) fn decode(
        b: &[u8; 512],
    ) -> Result<Self, FixedControlError> {
        if &b[..8] != b"CGLGAS01"
            || !checked(b)
            || b[8..16].iter().chain(b[224..480].iter()).any(|b| *b != 0)
        {
            return Err(FixedControlError::Invalid(
                FixedControlProblem::InvalidRecord,
            ));
        }
        Ok(Self {
            database: FixedFileStamp::decode_checkpoint(b[16..96].try_into().unwrap())?,
            manifest: FixedFileStamp::decode_checkpoint(b[96..176].try_into().unwrap())?,
            cache: FileIdentity::from_fixed_words(num(&b[176..]), num(&b[184..])),
            epoch: b[192..224].try_into().unwrap(),
        })
    }
}
