//! The Joback group-contribution estimates from caller sums of contributions.
//!
//! Status: planned. Row `JOBACK-ESTIMATION` writes this module and its test file `tests/joback.rs`, and sets
//! `status: implemented` in `spec/joback.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn joback_tb<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_tm<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>
//! pub fn joback_pc<T: Float>(atoms: T, sum: T) -> Result<T, Error>
//! pub fn joback_vc<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_hf<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_gf<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_hvap<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_hfus<T: Float>(sum: T) -> Result<T, Error>
//! pub fn joback_cp<T: Float>(sums: &[T; 4], t: T) -> Result<T, Error>
//! pub fn joback_viscosity<T: Float>(mw: T, sums: &[T; 2], t: T) -> Result<T, Error>
//! ```
//!
//! `sum` is `sum_k n_k v_k` of the Joback contributions of one property (`crate::groups::group_sum`);
//! the crate holds no Joback table (scope cut 1 of `PLAN.md`). `tb` in K, `atoms` the number of
//! atoms of the molecule, `mw` in g/mol, `t` in K. Results in SI units: K, Pa, m^3/mol, J/mol,
//! J/(mol K), Pa s.
//!
//! Input rules, in the order of the signature: `sum`, `sums` (`finite`, `finite_array`), `tb`,
//! `atoms`, `mw`, `t` (`positive`).
//!
//! Method:
//!
//! ```text
//! joback_tb   = 198 + sum                       joback_tm   = 122.5 + sum
//! joback_tc   = tb / ((0.584 + 0.965 sum) - sum sum)
//! joback_pc   = 1e5 / (d d),  d = (0.113 + 0.0032 atoms) - sum
//! joback_vc   = (17.5 + sum) * 1e-6             joback_hf   = (68.29 + sum) * 1e3
//! joback_gf   = (53.88 + sum) * 1e3             joback_hvap = (15.30 + sum) * 1e3
//! joback_hfus = (-0.88 + sum) * 1e3
//! joback_cp   = a0 + t (a1 + t (a2 + t a3)),
//!   a0 = s0 - 37.93, a1 = s1 + 0.210, a2 = s2 - 3.91e-4, a3 = s3 + 2.06e-7
//! joback_viscosity = mw * exp(((s0 - 597.82) / t + s1) - 11.202)
//! ```
//!
//! Results: `joback_hf`, `joback_gf`, `joback_hfus`, `joback_cp` through `value`; the others
//! through `value_positive`.
//!
//! Fixture layout: `x = [sum]`, `[tb, sum]` or `[atoms, sum]`; `joback_cp`: case `sums`, column
//! `t`; `joback_viscosity`: case `mw`, `sums`, column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
