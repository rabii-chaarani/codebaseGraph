use crate::storage::locks::FixedControlError as Error;

use super::super::super::{ReferenceEpoch, ReferenceEpochRecord, ReferenceScopeRecord};
use super::identities;

mod validate;

impl ReferenceEpoch {
    /// Resume still compares this recorded epoch while holding the live guards.
    pub(crate) fn decode_checkpoint(input: &[u8; 512]) -> Result<Self, Error> {
        validate::header(input)?;
        let identity = |index| identities::read(input, index);
        let reference_roots = validate::roots(input)?;
        Ok(Self {
            file: identity(0),
            record: ReferenceEpochRecord {
                version: 2,
                root: identity(1),
                use_lock: identity(2),
                use_incarnation: input[184..216].try_into().unwrap(),
                cohort: identity(3),
                scope: ReferenceScopeRecord {
                    kind: input[12],
                    destination: identity(4),
                    writer: identity(5),
                    address: input[248..280].try_into().unwrap(),
                    reference_roots,
                },
                incarnation: input[216..248].try_into().unwrap(),
                activity: identity(6),
                serial: identity(7),
                counter: u64::from_le_bytes(input[16..24].try_into().unwrap()),
                covered: input[13] == 1,
            },
        })
    }
}
