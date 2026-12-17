use super::*;
impl StorageExecution {
    pub(in crate::api::materialization) fn previous_manifest(&self) -> &Option<NativeManifest> {
        match self {
            Self::Direct {
                previous_manifest, ..
            }
            | Self::Managed {
                previous_manifest, ..
            } => previous_manifest,
        }
    }

    pub(in crate::api::materialization) fn artifact_root(&self) -> &Path {
        match self {
            Self::Direct { artifact_root, .. } | Self::Managed { artifact_root, .. } => {
                artifact_root
            }
        }
    }
}
