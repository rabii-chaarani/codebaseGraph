use super::{ByteSource, CatalogCursor, NativeUnknown};

impl<S: ByteSource + ?Sized> CatalogCursor<'_, S> {
    pub(in super::super) fn flag(&mut self) -> Result<bool, NativeUnknown> {
        match self.byte()? {
            0 => Ok(false),
            1 => Ok(true),
            value => Err(self.fail(u64::from(value))),
        }
    }

    pub(in super::super) fn primitive(&mut self) -> Result<(u8, u8), NativeUnknown> {
        let [logical, physical, category] = self.array()?;
        if category != 0
            || !matches!(
                (logical, physical),
                (0, 0)
                    | (22, 1)
                    | (23, 2)
                    | (27, 6)
                    | (28, 7)
                    | (30, 9)
                    | (32, 11)
                    | (42, 14)
                    | (50, 20)
                    | (60, 21)
            )
        {
            let tag = (u64::from(logical) << 16) | (u64::from(physical) << 8) | u64::from(category);
            return Err(self.fail(tag));
        }
        Ok((logical, physical))
    }
}
