use super::*;

pub(super) struct Budget(usize);
impl Budget {
    pub(super) fn new() -> Self {
        Self(256 << 20)
    }
    pub(super) fn charge<T>(&mut self, n: usize) -> Result<()> {
        let bytes = n.checked_mul(size_of::<T>()).ok_or_else(invalid)?;
        self.0 = self.0.checked_sub(bytes).ok_or_else(invalid)?;
        Ok(())
    }

    pub(super) fn reserve<T>(&mut self, n: usize) -> Result<Vec<T>> {
        self.charge::<T>(n)?;
        let mut values = Vec::new();
        values.try_reserve_exact(n).map_err(|_| invalid())?;
        self.charge::<T>(values.capacity() - n)?;
        Ok(values)
    }
    pub(super) fn preview(&mut self, text: &str) -> Result<String> {
        let mut bytes = self.reserve::<u8>(text.len())?;
        bytes.extend_from_slice(text.as_bytes());
        String::from_utf8(bytes).map_err(|_| invalid())
    }
}
