use super::*;
impl std::ops::Deref for GuardianChild {
    type Target = Child;
    fn deref(&self) -> &Child {
        self.0.as_ref().expect("guardian exists")
    }
}
impl std::ops::DerefMut for GuardianChild {
    fn deref_mut(&mut self) -> &mut Child {
        self.0.as_mut().expect("guardian exists")
    }
}
impl Drop for GuardianChild {
    fn drop(&mut self) {
        if let Some(mut child) = self.0.take() {
            if !matches!(child.try_wait(), Ok(Some(_))) {
                thread::spawn(move || {
                    let _ = child.wait();
                });
            }
        }
    }
}
