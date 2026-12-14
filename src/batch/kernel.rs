//! The scalar lane kernel: chunks of at most [`LANES`] lanes, each lane the scalar function.

use crate::error::Error;
use crate::float::Float;

/// The most lanes in one chunk.
pub(crate) const LANES: usize = 64;

/// Runs `f` on every lane of `t`, one chunk of at most [`LANES`] lanes at a time.
///
/// The caller has checked that `t` and `out` have the same length. Each lane gets the result
/// of the scalar function, so the bits are the same. The chunks live on the stack of the
/// caller's slices: nothing is allocated.
pub(crate) fn run<T: Float>(
    t: &[T],
    out: &mut [Result<T, Error>],
    f: impl Fn(T) -> Result<T, Error>,
) {
    for (tc, oc) in t.chunks(LANES).zip(out.chunks_mut(LANES)) {
        for (&ti, o) in tc.iter().zip(oc.iter_mut()) {
            *o = f(ti);
        }
    }
}

/// The name of the kernel in use.
pub(crate) const fn name() -> &'static str {
    "scalar"
}
