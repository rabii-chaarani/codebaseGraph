use super::{Step, Walk};

impl Walk {
    pub(super) fn ascend(&mut self, depth: &mut usize) -> Step {
        if *depth == 0 {
            return Step::Done;
        }
        *depth -= 1;
        self.dirs[*depth] = None;
        self.path.as_mut().unwrap().depth = *depth;
        Step::Continue
    }
}
