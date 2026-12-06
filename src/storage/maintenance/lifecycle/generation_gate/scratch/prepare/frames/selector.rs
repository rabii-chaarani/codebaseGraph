use crate::error::NativeError;
use crate::storage::locks::RootedDirectory;

use crate::storage::layout::generation::file_evidence::stamp::stamp;
use crate::storage::maintenance::lifecycle::generation_gate::files::exact::exact;
use crate::storage::maintenance::lifecycle::generation_gate::gate::names::images::START_SELECTOR;
use {
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::binding::BoundBinding,
    crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare::frames::Selector,
};

pub(in crate::storage::maintenance::lifecycle::generation_gate::scratch::prepare) fn selector(
    root: &RootedDirectory,
    binding: &BoundBinding,
) -> Result<Selector, NativeError> {
    let file = root.open_readonly_file(START_SELECTOR)?;
    let stamp = stamp(&file)?;
    let image = exact(&file)?;
    if stamp.identity() != binding.fact.selector {
        return Err(NativeError::InvalidInput(
            "generation_gate_selector_changed".into(),
        ));
    }
    Ok(Selector { file, image, stamp })
}
