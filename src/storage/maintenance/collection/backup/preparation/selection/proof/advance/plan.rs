use crate::storage::maintenance::collection::backup::BackupAddress;

use super::Request;
use crate::storage::maintenance::legacy::stream::association::{
    context::AssociationScope, AssociationRequest,
};

pub(super) fn request<'a>(request: &Request<'a>, address: BackupAddress) -> AssociationRequest<'a> {
    AssociationRequest {
        target: request.target,
        scope: AssociationScope {
            domain: request.domain,
            expected: request.expected,
            artifact_root_path: request.domain.artifact_root(),
            repository_root: &request.target.repository_root,
            owner: None,
            backup: Some(address),
        },
        memory: request.memory,
        cancel: request.cancel,
    }
}
