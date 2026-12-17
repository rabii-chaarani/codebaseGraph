use super::*;
impl Contained {
    pub fn spawn(spec: &SpawnSpec, d: &mut BuildDescriptorV2) -> Result<Self, String> {
        let (fifo, writer) = fifo::open(d)?;
        let (lifetime_reader, lifetime_writer) = lifetime::pipe()?;
        let mut command = launch::command(spec, d, &writer, lifetime_reader.as_raw_fd())?;
        write_json(&d.lifecycle_dir.join("proof.json"), d)?;
        let mut child = command.spawn().map_err(err)?;
        let gate = child.stdin.take();
        let contained = Self {
            child,
            gate,
            fifo,
            writer: Some(writer),
            proof: d.clone(),
            _lifetime_writer: lifetime_writer,
            teardown_attempted: false,
        };
        drop(lifetime_reader);

        contained.acknowledge()
    }
}
