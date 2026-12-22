use super::*;
impl<'a> Decoded<'a> {
    pub(in crate::storage::maintenance::legacy::association) fn open(
        physical: &'a dyn ByteSource,
        memory: &CleanupMemory,
        cancel: &'a dyn Fn() -> bool,
    ) -> Result<Option<Self>, ValidationIssue> {
        let mut magic = [0; 4];
        if physical.read_at(0, &mut magic)? != 4 || magic != MAGIC {
            return Ok(None);
        }
        let budget = memory.reserve(3 * 1024 * 1024)?;
        let page = memory.reserve(PAGE)?.bytes(PAGE)?;
        let stream = input::open(physical, cancel)?;
        let len = stream.remaining();
        let mut cursor = Cursor {
            stream,
            page,
            start: 0,
            end: 0,
        };
        cursor.verify(len, cancel)?;
        Ok(Some(Self {
            physical,
            cancel,
            len,
            cursor: RefCell::new(cursor),
            _codec: budget,
        }))
    }
}
