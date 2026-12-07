use super::{Error, FileIdentity, Ledger, ReferenceDomain};
use crate::storage::locks::path_identity;
use {
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::errors::native,
    crate::storage::maintenance::lifecycle::ownership::legacy_coverage::images::copy_bytes,
};

pub(super) fn image(
    domain: &ReferenceDomain,
    ledger: Ledger,
    own: FileIdentity,
    out: &mut [u8],
) -> Result<usize, Error> {
    use crate::storage::maintenance::lifecycle::admission::RootOriginBinding;
    use crate::storage::maintenance::lifecycle::generation_gate::gate::binding::GateBinding;
    let generations =
        path_identity(&domain.destination_root.join("generations")).map_err(native)?;
    let bytes = GateBinding {
        managed: ledger.binding.managed,
        generations,
        writer: ledger.binding.writer,
        gate: ledger.ids[11],
        binding: own,
        data: [ledger.ids[12], ledger.ids[13]],
        selector: ledger.ids[14],
        parent: RootOriginBinding {
            root: ledger.binding.artifact,
            coordination: ledger.binding.coordination,
            cohort: ledger.ids[5],
            publication_binding: ledger.ids[4],
            incarnation: ledger.binding.nonce,
        },
        nonce: ledger.binding.nonce,
    }
    .encode();
    Ok(copy_bytes(&bytes, out))
}
