//! The DIPPR equation forms 100, 101, 102, 104, 105, 106 and 107 with caller coefficients.
//!
//! Status: planned. Row `DIPPR-EQUATION-FORMS` writes this module and its test file `tests/dippr.rs`, and sets
//! `status: implemented` in `spec/dippr.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn dippr_100<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! pub fn dippr_101<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! pub fn dippr_102<T: Float>(c: &[T; 4], t: T) -> Result<T, Error>
//! pub fn dippr_104<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! pub fn dippr_105<T: Float>(c: &[T; 4], t: T) -> Result<T, Error>
//! pub fn dippr_106<T: Float>(c: &[T; 5], tc: T, t: T) -> Result<T, Error>
//! pub fn dippr_107<T: Float>(c: &[T; 5], t: T) -> Result<T, Error>
//! ```
//!
//! `c` holds the coefficients `[A, B, C, D, E]` (or `[A, B, C, D]`) in the caller's units; `t` is
//! the temperature in K. The crate holds no DIPPR coefficients (they are licensed data: scope cut
//! 1 of `PLAN.md`); the caller loads its own.
//!
//! Input rules, in this order: `c` with `finite_array("c", c)`; `dippr_105`: `c[1] > 0` and
//! `c[2] > 0`, else `invalid("c", ..)`; `dippr_107`: `c[2] > 0` and `c[4] > 0`, else
//! `invalid("c", ..)`; `dippr_106`: `tc` `positive`; `t` `positive`; then `dippr_105`:
//! `at_most("t", t, c[2])`, `dippr_106`: `at_most("t", t, tc)`. Destructure the array
//! (`let [a, b, cc, d, e] = finite_array("c", c)?;`): library code may not index.
//!
//! Method:
//!
//! ```text
//! 100: (((E t + D) t + C) t + B) t + A
//! 101: exp(((A + B / t) + C ln t) + D pow(t, E))
//! 102: (A pow(t, B)) / ((1 + C / t) + D / (t t))
//! 104: (((A + B / t) + C / t3) + D / t8) + E / t9,  t3 = (t t) t, t8 = (t3 t3)(t t), t9 = t8 t
//! 105: A / pow(B, 1 + pow(w, D)),  w = (C - t) / C
//! 106: A pow(w, e),  w = (tc - t) / tc, tr = t / tc, tr2 = tr tr, e = ((B + C tr) + D tr2) + E (tr2 tr)
//! 107: (A + B (u / sinh u)^2) + D (v / cosh v)^2,  u = C / t, v = E / t, x^2 = x * x
//! ```
//!
//! Results: `dippr_101` through `value_positive`; the others through `value` (the sign of `A`
//! is the caller's). An overflow of `sinh` or `cosh` gives the limit 0 of the ratio.
//!
//! Fixture layout: case field `c` (and `tc` for 106), column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
