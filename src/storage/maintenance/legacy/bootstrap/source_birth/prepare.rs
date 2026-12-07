use super::{promotion, PreparedSourceBirth};
use crate::storage::locks::{FixedControlError, RootedDirectory};
use crate::storage::maintenance::legacy::guard::SourceCreationCapsule;
use std::path::{Path, PathBuf};
use {
    crate::storage::maintenance::collection::budget::CleanupMemory,
    crate::storage::maintenance::collection::budget::MemoryBox,
};

impl PreparedSourceBirth {
    #[inline(never)]
    pub(in crate::storage::maintenance::legacy::bootstrap) fn prepare(
        root_path: &Path,
        paths: &[PathBuf; 3],
        capsule: SourceCreationCapsule,
        memory: &CleanupMemory,
    ) -> Result<MemoryBox<Self>, FixedControlError> {
        let floor = memory
            .reserve(std::mem::size_of::<Self>() * 2 + 16384)
            .map_err(FixedControlError::Resource)?;
        let capsule_image = capsule.encode();
        let root = RootedDirectory::open_readonly_root(root_path, capsule.template.root)?;
        let promotion = promotion::prepare::read(&root, paths, &capsule, &capsule_image, memory)?;
        MemoryBox::new(
            Self {
                capsule,
                capsule_image,
                promotion,
                pending: false,
                _floor: floor,
            },
            memory,
        )
        .map_err(FixedControlError::Resource)
    }
}
