use super::{Error, FileIdentity, Ledger, ReferenceDomain};
use crate::storage::locks::path_identity;
use crate::storage::maintenance_ownership::legacy_coverage::{errors::native, images::copy_bytes};

pub(super) fn image(
    domain: &ReferenceDomain,
    ledger: Ledger,
    own: FileIdentity,
    out: &mut [u8],
) -> Result<usize, Error> {
    use crate::storage::maintenance_generation_gate::gate::binding::GateBinding;
    use crate::storage::maintenance_generation_gate::receipts::origin::scope::GenerationOriginScope;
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
        parent: GenerationOriginScope {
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
