/// Validated opaque target identity; paths/proofs belong to the accounted driver.
/// Equality must include the installation and physical destination incarnation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct TargetBinding(pub(crate) [u8; 32]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DriverError {
    ResourceLimit,
    Preparation,
    Mutation,
    Panicked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AttemptOutcome {
    Complete,
    Pending,
    Deferred,
    Cancelled,
    Failed(DriverError),
}

/// Fixed-size control evidence, deliberately distinct from measured storage health.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DriverSnapshot {
    pub(crate) binding: TargetBinding,
    pub(crate) generation: u64,
    pub(crate) requested: bool,
    pub(crate) pending: bool,
    pub(crate) running: bool,
    pub(crate) liveness: DriverLiveness,
    pub(crate) last_attempt: Option<AttemptRecord>,
    pub(crate) failure: Option<DriverError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AttemptRecord {
    pub(crate) binding: TargetBinding,
    pub(crate) generation: u64,
    pub(crate) request_sequence: u64,
    pub(crate) triggers: u8,
    pub(crate) outcome: AttemptOutcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DriverLiveness {
    Running,
    Stopping,
    Stopped,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RequestDisposition {
    Enqueued,
    UnboundConfirmation,
    Stopped,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trigger {
    Startup = 1,
    Completion = 2,
    #[cfg(test)]
    Health = 4,
    Continuation = 8,
}
