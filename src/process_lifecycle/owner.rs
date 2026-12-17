use super::*;
pub(super) fn monitor() -> Arc<AtomicBool> {
    let owner_gone = Arc::new(AtomicBool::new(false));
    let monitor = owner_gone.clone();
    thread::spawn(move || {
        let mut byte = [0];
        loop {
            match std::io::stdin().read(&mut byte) {
                Ok(0) | Err(_) => {
                    monitor.store(true, Ordering::Release);
                    break;
                }
                Ok(_) => {}
            }
        }
    });
    owner_gone
}
