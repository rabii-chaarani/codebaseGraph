use super::*;

pub(super) struct Active {
    pub progress: Option<thread::JoinHandle<ProgressDrainStats>>,
    pub descriptor: BuildDescriptorV2,
    pub pid: u32,
    pub child: PreparedChild,
    // Fields drop in declaration order. Keep workspace ownership through child teardown.
    pub job: Job,
}
