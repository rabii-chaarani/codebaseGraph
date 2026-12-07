#[cfg(test)]
thread_local! {pub(crate) static METADATA_WRITE_CUT:std::cell::RefCell<Option<usize>>=const {std::cell::RefCell::new(None)};}

pub(super) fn after_write() {
    METADATA_WRITE_CUT.with(|cut| {
        let mut cut = cut.borrow_mut();
        if let Some(remaining) = cut.as_mut() {
            *remaining -= 1;
            if *remaining == 0 {
                *cut = None;
                panic!("fixture durable metadata write cut");
            }
        }
    });
}
