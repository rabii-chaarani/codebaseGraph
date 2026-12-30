use super::Primary;
use std::cell::Cell;
impl<E: Copy> Primary<E> {
    pub(super) fn new() -> Self {
        Self(Cell::new(None))
    }
    pub(super) fn observe<T>(&self, result: Result<T, E>) -> Result<T, E> {
        if let Err(error) = &result {
            if self.0.get().is_none() {
                self.0.set(Some(*error));
            }
        }
        result
    }
    pub(super) fn finish<T, F: From<E>>(&self, result: Result<T, F>) -> Result<T, F> {
        match self.0.get() {
            Some(error) => Err(error.into()),
            None => result,
        }
    }
}

#[test]
fn positional_error_survives_parser_translation() {
    use std::io::ErrorKind::*;
    let primary = Primary::new();
    let read: Result<usize, _> = primary.observe(Err(PermissionDenied));
    let translated = read.map_err(|_| InvalidData);
    assert_eq!(primary.finish(translated), Err(PermissionDenied));
}
