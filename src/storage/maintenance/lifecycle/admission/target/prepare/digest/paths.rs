use super::super::super::super::{BoundConfiguration, Entry};
use sha2::{Digest, Sha256};

pub(super) fn add_entry(hash: &mut Sha256, entry: &Entry) {
    hash.update(entry.path.as_os_str().as_encoded_bytes());
    if let Some(stamp) = entry.stamp {
        let (a, b) = stamp.identity().fixed_words();
        hash.update([1]);
        hash.update(a.to_le_bytes());
        hash.update(b.to_le_bytes());
    } else {
        hash.update([0]);
    }
}

pub(super) fn add_configuration(hash: &mut Sha256, binding: &BoundConfiguration) {
    hash.update(binding.config_path.as_os_str().as_encoded_bytes());
    if let Some(stamp) = binding.config_stamp {
        hash.update(stamp.binding_digest());
    }
    if let Some(pair) = &binding.direct {
        hash.update(pair.database.as_os_str().as_encoded_bytes());
        hash.update([0]);
        hash.update(pair.manifest.as_os_str().as_encoded_bytes());
    } else {
        hash.update(binding.storage.as_os_str().as_encoded_bytes());
    }
}
