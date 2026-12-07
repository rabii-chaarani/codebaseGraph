use crate::storage::locks::{FixedControlError, FixedControlKind, FixedFileStamp, RootedDirectory};
use crate::storage::maintenance::legacy::generations_engine::{optional_file, ControlLeaf};
use crate::storage::maintenance::lifecycle::generation_gate::names::resource::resource_name_for;

pub(super) fn capture(
    directory: &RootedDirectory,
) -> Result<[Option<ControlLeaf>; 5], FixedControlError> {
    let resource = resource_name_for(b"graph.ldb");
    let manifest = resource_name_for(b"manifest.json");
    let names: [&[u8]; 5] = [
        b"lease.lock",
        b".database-use-family.lock",
        &resource,
        &manifest,
        b"graph.ldb.lock",
    ];
    let mut controls: [Option<ControlLeaf>; 5] = std::array::from_fn(|_| None);
    for (index, name) in names.iter().enumerate() {
        if let Some(file) = optional_file(directory, name)? {
            controls[index] = Some(ControlLeaf {
                name: name.to_vec(),
                stamp: FixedFileStamp::capture(&file, FixedControlKind::File)?,
                file: Some(file),
            });
        }
    }
    verify_names(directory, &names)?;
    Ok(controls)
}

fn verify_names(directory: &RootedDirectory, names: &[&[u8]; 5]) -> Result<(), FixedControlError> {
    let mut scratch = [0; 4096];
    let mut count = 0;
    directory.visit_entries(&mut scratch, &mut |entry| {
        count += 1;
        if count > 100 || !names.contains(&entry) {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(())
    })?;
    Ok(())
}
