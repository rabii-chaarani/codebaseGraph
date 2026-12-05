use crate::storage::locks::{FileIdentity, RootedDirectory};
use crate::storage::maintenance_admission::RootOriginBinding;
use crate::storage::maintenance_generation_gate::receipts::final_record::read::read_final;
use crate::storage::maintenance_generation_gate::receipts::origin::read::read_origin;
use crate::storage::maintenance_generation_gate::receipts::{
    archive::GenerationReceipts, images::ReceiptImages,
};
use crate::storage::maintenance_generations::inventory::evidence_error::EvidenceError;

pub(super) fn read(
    directory: &RootedDirectory,
    managed: FileIdentity,
    generation: &[u8],
    scope: RootOriginBinding,
) -> Result<GenerationReceipts, EvidenceError> {
    let (origin, origin_image, _) = read_origin(directory, managed)?;
    let len = usize::from(origin.generation_len);
    if len != generation.len() || &origin.generation[..len] != generation || origin.scope != scope {
        return Err(EvidenceError::Changed);
    }
    let (_, final_image, _) = read_final(directory, origin.final_source(), &origin_image)?;
    Ok(GenerationReceipts {
        origin,
        images: ReceiptImages {
            origin: origin_image,
            final_record: final_image,
        },
    })
}
