use super::*;
pub(super) fn pointer(token: &GenerationToken) -> GenerationPointer {
    GenerationPointer {
        generation_id: token.generation_id.clone(),
        sequence: token.sequence,
    }
}
impl ProjectionStore {
    pub fn begin_generation(&self) -> GenerationToken {
        let mut runtime = self
            .runtime
            .lock()
            .expect("projection runtime mutex poisoned");
        runtime.latest_issued_sequence += 1;
        let sequence = runtime.latest_issued_sequence;
        drop(runtime);

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();

        GenerationToken {
            generation_id: format!("gen-{sequence:020}-{unique:x}"),
            sequence,
        }
    }
}
