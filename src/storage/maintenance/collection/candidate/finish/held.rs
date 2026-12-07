use super::Work;

pub(super) fn release(selected: &mut Work) {
    match selected {
        Work::Leaf {
            held_file,
            post_rename,
            ..
        } => {
            // Release the retained payload only after mutation authority is returned.
            let _observed_own_transition = post_rename.take();
            drop(held_file.take());
        }
        Work::Terminal(work) => drop(work.held_payload.take()),
        _ => {}
    }
}
