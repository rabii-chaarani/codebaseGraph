use super::*;
pub(super) struct Reader<'a>(pub &'a [u8]);
impl<'a> Reader<'a> {
    pub(super) fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, tail) = self.0.split_at_checked(n).ok_or_else(invalid)?;
        self.0 = tail;
        Ok(head)
    }
    pub(super) fn number(&mut self) -> Result<usize> {
        let mut n = 0u32;
        for shift in [0, 7, 14, 21, 28] {
            let b = self.take(1)?[0];
            require(shift != 28 || b < 16)?;
            n |= u32::from(b & 127) << shift;
            if b < 128 {
                require(shift == 0 || b != 0)?;
                return Ok(n as usize);
            }
        }
        Err(invalid())
    }
    pub(super) fn child_index(&mut self) -> Result<usize> {
        // Native child counts fit u32 and indices are zero-based.
        let index = self.number()?;
        require(index < u32::MAX as usize)?;
        Ok(index)
    }
    pub(super) fn count(&mut self, min_bytes: usize) -> Result<usize> {
        let n = self.number()?;
        require(n <= self.0.len() / min_bytes)?;
        Ok(n)
    }
    pub(super) fn text(&mut self) -> Result<&'a str> {
        let n = self.number()?;
        std::str::from_utf8(self.take(n)?).map_err(|_| invalid())
    }

    pub(super) fn relations(&mut self, i: usize) -> Result<(Option<usize>, usize, usize, usize)> {
        let distance = self.number()?;
        require(distance <= i && (distance == 0) == (i == 0))?;
        let parent = (distance != 0).then_some(i - distance);
        let children = self.number()?;
        let size = self.number()?;
        require(children < size)?;
        let subtree_end = i.checked_add(size).ok_or_else(invalid)?;
        let child_index = self.child_index()?;
        Ok((parent, children, subtree_end, child_index))
    }
    pub(super) fn span(
        &mut self,
        lines: &[usize],
        len: usize,
    ) -> Result<(std::ops::Range<usize>, std::ops::RangeInclusive<usize>)> {
        let start = self.number()?;
        let width = self.number()?;
        require(start <= len && width <= len - start)?;
        let bytes = start..start + width;
        let row = |at| lines.partition_point(|&b| b <= at);
        let lines = row(start)..=row(bytes.end);
        Ok((bytes, lines))
    }
}
