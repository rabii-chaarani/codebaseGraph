use super::*;
impl Statistics {
    pub(in crate::coordinator::dispatch) fn wait(&mut self, time: Duration) {
        sample(&mut self.wait, time);
    }
    pub(in crate::coordinator::dispatch) fn finish(&mut self, time: Duration) {
        sample(&mut self.work, time);
        self.completed += 1;
    }
    pub(in crate::coordinator::dispatch) fn abort(&mut self, timeout: bool) {
        if timeout {
            self.expired += 1;
        } else {
            self.cancelled += 1;
        }
    }
}
fn sample(samples: &mut VecDeque<u64>, time: Duration) {
    if samples.len() == 256 {
        samples.pop_front();
    }
    samples.push_back(time.as_millis() as u64);
}
