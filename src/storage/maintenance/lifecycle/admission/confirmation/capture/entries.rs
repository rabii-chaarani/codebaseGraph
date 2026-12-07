use super::super::super::{
    AdmissionError, DirectLayout, Entry, FixedControlScratch, Kind, MaintenanceTarget,
};

pub(super) fn legacy_confirmation_entries(
    target: &MaintenanceTarget,
    scratch: &mut FixedControlScratch,
) -> Result<[Entry; 5], AdmissionError> {
    let pair = crate::storage::inventory::default_direct(target);
    let cache = DirectLayout::new(&pair.database, &pair.manifest).artifact_root_path();
    Ok([
        Entry::prepare(pair.database, Kind::File, true, scratch)?,
        Entry::prepare(pair.manifest, Kind::File, true, scratch)?,
        Entry::prepare(
            target.state_root.join("artifacts"),
            Kind::Directory,
            true,
            scratch,
        )?,
        Entry::prepare(cache, Kind::Directory, true, scratch)?,
        Entry::prepare(
            target.state_root.join(
                std::str::from_utf8(crate::storage::maintenance::legacy::guard::STATE).unwrap(),
            ),
            Kind::File,
            true,
            scratch,
        )?,
    ])
}
