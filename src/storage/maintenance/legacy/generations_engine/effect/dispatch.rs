use super::{application::Application, leaf, metadata, phase, root, transport};
use crate::storage::locks::FixedControlError;
use crate::storage::maintenance::legacy::generations_engine::Action;

pub(super) fn advance(
    app: &mut Application<'_>,
    action: &mut Action,
) -> Result<(), FixedControlError> {
    match action {
        Action::Association(step) => transport::association(app, step),
        Action::Custody(step) => transport::custody(app, step),
        Action::Metadata(action) => metadata::publish(app, action),
        Action::Leaf(action) => leaf::advance(app, action),
        Action::Root(action) => root::advance(app, action),
        action => phase::advance(app, action),
    }
}
