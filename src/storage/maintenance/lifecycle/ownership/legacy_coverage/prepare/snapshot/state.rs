use super::{roots::Roots, seed, Error, ReferenceDomain};
use crate::storage::locks::{FileIdentity, FixedFileStamp};
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::controls::verify_birth,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger::Ledger,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::ledger_file::load,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::BYTES,
};

pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) struct Observed
{
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) ledger:
        Ledger,
    pub(in crate::storage::maintenance::lifecycle::ownership::legacy_coverage::prepare) expected:
        Option<([u8; BYTES], FixedFileStamp)>,
}

pub(super) fn open(
    domain: &ReferenceDomain,
    roots: &Roots,
    coordination: FileIdentity,
    nonce: [u8; 32],
    scope: [u8; 32],
    read: &mut [u8; 4096],
) -> Result<Observed, Error> {
    match load(&roots.artifact, read)? {
        Some(state) => {
            verify_birth(&state.file, state.ledger.operation)?;
            Ok(Observed {
                ledger: state.ledger,
                expected: Some((state.bytes, state.stamp)),
            })
        }
        None => Ok(Observed {
            ledger: seed::create(domain, roots, coordination, nonce, scope)?,
            expected: None,
        }),
    }
}
