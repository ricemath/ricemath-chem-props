//! The scalar lane kernel: chunks of at most [`LANES`] lanes, each lane the scalar function.

use super::BatchError;
use crate::error::Error;
use crate::float::Float;

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// Runs `f` on every lane of `t`, one chunk of at most [`LANES`] lanes at a time.
pub(crate) fn run<T: Float>(
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if t.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            expected: t.len(),
            got: out.len(),
        });
    }
    for (tc, oc) in t.chunks(LANES).zip(out.chunks_mut(LANES)) {
        for (&ti, o) in tc.iter().zip(oc.iter_mut()) {
            *o = f(ti);
        }
    }
    Ok(())
}
