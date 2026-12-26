use crate::api::refresh::filter::WatchEventFilter;
use crate::api::refresh::service::RefreshServiceContext;
use std::sync::Arc;
use std::time::Duration;

pub(super) struct LeaderWatch<'a> {
    pub(super) service: RefreshServiceContext<'a>,
    pub(super) filter: &'a Arc<WatchEventFilter>,
    pub(super) reconcile_interval: Duration,
}
