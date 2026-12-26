use crate::error::NativeError;
use std::fs::File;

use crate::storage::locks::{FixedFileStamp, RootedDirectory};

use crate::storage::maintenance::lifecycle::generation_gate::{
    files::record,
    gate::{binding::GateBinding, names::binding::START_BINDING},
    receipts::origin::owner::OriginOwner,
};

mod verify;
pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) struct BoundBinding
{
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fact:
        GateBinding,
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) file: File,
    pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) stamp:
        FixedFileStamp,
}

pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn read(
    root: &RootedDirectory,
    owner: OriginOwner,
) -> Result<BoundBinding, NativeError> {
    let (file, image, stamp) = record::read(root, START_BINDING)?;
    let fact = GateBinding::decode(&image)
        .ok_or_else(|| NativeError::InvalidInput("generation_gate_unknown".into()))?;
    verify::scope(root, &fact, stamp.identity(), owner)?;
    Ok(BoundBinding { fact, file, stamp })
}
