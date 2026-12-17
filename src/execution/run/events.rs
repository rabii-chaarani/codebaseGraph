use super::*;

impl progress::Progress {
    pub(super) fn report(&mut self, phase: &str, index: usize, total: usize, path: &str) {
        self.0.insert(
            phase.to_string(),
            ProgressEvent {
                phase: phase.to_string(),
                current: index + 1,
                total,
                path: Some(path.to_string()),
            },
        );
    }
}
