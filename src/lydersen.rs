//! The Lydersen critical-property estimates from caller sums of contributions.
//!
//! Status: planned. Row `LYDERSEN-AND-CONSTANTINOU-GANI` writes this module and its test file `tests/lydersen.rs`, and sets
//! `status: implemented` in `spec/lydersen.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn lydersen_tc<T: Float>(tb: T, sum: T) -> Result<T, Error>
//! pub fn lydersen_pc<T: Float>(mw: T, sum: T) -> Result<T, Error>
//! pub fn lydersen_vc<T: Float>(sum: T) -> Result<T, Error>
//! ```
//!
//! `sum` as in `crate::joback` (the Lydersen contributions of one property); `tb` in K, `mw` in
//! g/mol; results in K, Pa, m^3/mol. The crate holds no Lydersen table.
//!
//! Input rules, in the order of the signature: `tb`, `mw` `positive`; `sum` `finite`.
//!
//! Method:
//!
//! ```text
//! lydersen_tc = tb / ((0.567 + sum) - sum sum)
//! lydersen_pc = (101325 mw) / (d d),  d = 0.34 + sum
//! lydersen_vc = (40 + sum) * 1e-6
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: `x = [tb, sum]`, `[mw, sum]`, `[sum]`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
