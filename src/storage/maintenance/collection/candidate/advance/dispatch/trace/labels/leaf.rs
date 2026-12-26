use crate::storage::maintenance::collection::candidate::LeafAction;

pub(super) fn label(action: LeafAction) -> &'static str {
    match action {
        LeafAction::Detach => "artifact detach",
        LeafAction::UnlinkPayload => "artifact payload unlink",
        LeafAction::UnlinkReceipt => "artifact receipt unlink",
    }
}
