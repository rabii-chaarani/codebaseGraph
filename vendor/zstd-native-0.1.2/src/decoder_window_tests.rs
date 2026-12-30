use super::*;

struct ResetLoop;
impl Drop for ResetLoop {
    fn drop(&mut self) {
        crate::zstd_native::block::set_thread_seq_loop(None);
    }
}

#[test]
fn resolved_offsets_obey_window_in_each_sequence_path() {
    let good = include_bytes!("fixtures/at_window.zst");
    let bad = include_bytes!("fixtures/over_window.zst");
    let _reset = ResetLoop;
    let simd = crate::zstd_native::cpu::selected_paths().contains(&"bmi2");
    for specialized in [false, true] {
        if specialized && !simd {
            continue;
        }
        for long in [false, true] {
            crate::zstd_native::block::set_thread_seq_loop(Some(long));
            let mut decoder = Decompressor::new();
            decoder.block.cpu.bmi2 = specialized;
            let mut output = [0; 2400];
            assert_eq!(decoder.decompress_to_slice(good, &mut output).unwrap(), 1924);
            assert!(decoder.decompress_to_slice(bad, &mut output).is_err());
        }
    }
}
