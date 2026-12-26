use super::StringReader;
use crate::storage::maintenance::inspection::projection::ProjectionFailure;

impl StringReader<'_> {
    pub(in crate::storage::maintenance::inspection::projection::decode) fn hex4(
        &mut self,
    ) -> Result<u32, ProjectionFailure> {
        let mut value = 0;
        for _ in 0..4 {
            let digit = match self.byte()? {
                byte @ b'0'..=b'9' => byte - b'0',
                byte @ b'a'..=b'f' => byte - b'a' + 10,
                byte @ b'A'..=b'F' => byte - b'A' + 10,
                _ => return Err(ProjectionFailure::InvalidString),
            };
            value = (value << 4) | u32::from(digit);
        }
        Ok(value)
    }
}
