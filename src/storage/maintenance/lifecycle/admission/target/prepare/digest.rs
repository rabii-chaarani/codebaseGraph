mod paths;

use self::paths::{add_configuration, add_entry};
use super::super::super::BoundConfiguration;
use super::{paths::TargetParents, scope::TargetScope};
use sha2::{Digest, Sha256};

pub(super) fn binding(
    binding: &BoundConfiguration,
    scope: &TargetScope,
    parents: &TargetParents,
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"CGTARGET02");
    hash.update([u8::from(scope.legacy)]);
    hash.update(scope.nonce);
    for entry in [
        &scope.root,
        &scope.coordination,
        &parents.repository,
        &parents.state,
    ] {
        add_entry(&mut hash, entry);
    }
    add_configuration(&mut hash, binding);
    hash.finalize().into()
}
