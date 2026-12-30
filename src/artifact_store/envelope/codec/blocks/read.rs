use super::*;

impl<R: BufRead> Read for Blocks<R> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        if out.is_empty() {
            return Ok(0);
        }
        if self.left == 0 && self.sent == 3 {
            if self.last {
                return match self.input.fill_buf()? {
                    [] => Ok(0),
                    _ => Err(invalid()),
                };
            }
            self.next()?;
        }
        if self.sent < 3 {
            let n = (3 - self.sent).min(out.len());
            out[..n].copy_from_slice(&self.header[self.sent..self.sent + n]);
            self.sent += n;
            return Ok(n);
        }
        let n = out.len().min(self.left);
        self.input.read_exact(&mut out[..n])?;
        self.left -= n;
        Ok(n)
    }
}
