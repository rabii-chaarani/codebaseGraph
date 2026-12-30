use super::*;
impl<'a> Decoded<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn replay(
        physical: &'a dyn ByteSource,
        memory: &CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Result<Option<Self>, ValidationIssue> {
        if !input::compressed(physical)? {
            return Ok(None);
        }
        let budget = memory.reserve(3 * 1024 * 1024)?;
        let page = memory.reserve(PAGE)?.bytes(PAGE)?;
        let stream = input::open(physical, cancel)?;
        let len = stream.remaining();
        let cursor = Cursor {
            stream,
            page,
            start: 0,
            end: 0,
        };
        Ok(Some(Self {
            cancel,
            len,
            primary: Primary::new(),
            source: Replay {
                physical,
                cursor: RefCell::new(cursor),
                _codec: budget,
            },
        }))
    }
}
