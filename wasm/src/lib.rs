//! Numbered WebAssembly calls with caller-owned linear-memory buffers.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn given_wrong_call_when_run_then_bad_call_and_no_results() {
        STATE.with(|s| s.borrow_mut().out.push(42.0));
        assert_eq!(run::<f64>(u32::MAX), 100);
        STATE.with(|s| assert!(s.borrow().out.is_empty()));
        assert_eq!(run::<f32>(1), 100);
        assert_eq!(FUNCTION_NAMES.len(), 60);
    }
}
