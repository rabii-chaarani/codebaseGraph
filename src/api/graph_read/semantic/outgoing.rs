use super::*;
use edges::Walk;

impl Walk {
    pub fn run(&mut self, request: &mut Request) -> Result<()> {
        while let Some((caller, level)) = self.queue.pop_front() {
            let file = request.files[&caller.id.path].clone();
            let f = file
                .function(caller.id.ordinal)
                .ok_or_else(|| NativeError::InvalidInput("expected function".into()))?;
            for i in file.body_calls(f) {
                if !self.proceed(request, &file, i)? {
                    return Ok(());
                }
                if matches!(file.nodes[i].kind, "call" | "call_expression") {
                    self.visit(request, &file, i, &caller, level)?;
                }
            }
        }
        Ok(())
    }
}
