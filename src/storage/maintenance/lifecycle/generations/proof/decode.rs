use crate::storage::maintenance::lifecycle::generation_gate::receipts::final_record::Final;
use crate::storage::maintenance::lifecycle::generation_gate::receipts::origin::model::Origin;
use crate::storage::maintenance::lifecycle::generation_gate::wire::fingerprint::digest;
use crate::storage::maintenance::lifecycle::generations::proof::failure::InvalidProof;
use crate::storage::maintenance::lifecycle::generations::GENERATION_PROOF_BYTES;
use {
    crate::storage::maintenance::lifecycle::generation_gate::receipts::closed::ClosedReceipts,
    crate::storage::maintenance::lifecycle::generation_gate::receipts::images::ReceiptSlices,
};

use super::records::BoundProof;

pub(in crate::storage::maintenance::lifecycle::generations) fn bound(
    proof: &[u8; GENERATION_PROOF_BYTES],
) -> Result<BoundProof<'_>, InvalidProof> {
    let origin_image = proof[32..2080].try_into().unwrap();
    let final_image = proof[2080..2592].try_into().unwrap();
    let origin = Origin::decode(origin_image).ok_or(InvalidProof::Unknown)?;
    let final_record = Final::decode(final_image).ok_or(InvalidProof::Unknown)?;
    if final_record.origin_digest != digest(origin_image)
        || final_record.origin != origin.receipt
        || final_record.directory != origin.directory
        || final_record.generation != origin.generation
    {
        return Err(InvalidProof::MismatchedReceipts);
    }
    let source_epoch = u64::from_le_bytes(proof[8..16].try_into().unwrap());
    Ok(BoundProof {
        records: ClosedReceipts {
            origin,
            final_record,
        },
        images: ReceiptSlices {
            origin: origin_image,
            final_record: final_image,
        },
        source_epoch,
    })
}
