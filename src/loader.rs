//! A loader for caller coefficient records: one text line per record, checked, then evaluated.
//!
//! Status: planned. Row `USER-COEFFICIENT-LOADER` writes this module and its test file `tests/loader.rs`, and sets
//! `status: implemented` in `spec/loader.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub enum Form { Antoine, Wagner25, Wagner36, Dippr100, Dippr101, Dippr102, Dippr104, Dippr105, Dippr106, Dippr107, Nasa7, Shomate }
//! pub struct Record<'a> { pub compound: Compound<'a>, pub property: &'a str, pub form: Form, pub tmin: f64, pub tmax: f64, pub coefficients: [f64; 8], pub count: usize }
//! pub fn parse_record<'a>(line: &'a str) -> Result<Option<Record<'a>>, Error>
//! pub fn record_eval<T: Float>(record: &Record<'_>, t: T) -> Result<T, Error>
//! ```
//!
//! `Form` is `#[non_exhaustive]`, `Copy`, with `Debug`, `PartialEq`, `Eq`; `Record` derives `Clone`,
//! `Copy`, `Debug`, `PartialEq`. The record holds the coefficients in `coefficients[..count]`
//! (the rest 0). This is how a caller uses licensed data (DIPPR, `ChemSep`, Yaws, Poling, its own
//! fits) with the crate: the crate reads the caller's text and embeds no data. No allocation:
//! the record borrows the line; the caller reads the file (with `std` or not) and gives each line.
//!
//! Line format: eight fields separated by `;`, white space around a field ignored:
//! `name;inchikey;cid;property;form;tmin;tmax;coefficients`. `inchikey` and `cid` may be empty;
//! `property` is free text (for example `psat Pa`); `coefficients` are separated by white space.
//! An empty line, a line of white space only, or a line whose first non-space character is `#`
//! gives `Ok(None)`.
//!
//! Forms and their coefficients (`count`):
//! `antoine` 3 `[a, b, c]`; `wagner25`, `wagner36` 6 `[A, B, C, D, tc, pc]`; `dippr100`,
//! `dippr101`, `dippr104`, `dippr107` 5; `dippr102`, `dippr105` 4; `dippr106` 6 `[A, B, C, D, E, tc]`;
//! `nasa7` 7 (`cp / R` by `nasa7_cp_r`); `shomate` 8 (`cp` by `shomate_cp`).
//!
//! `parse_record` checks, in this order, with `crate::error::invalid` and the field name:
//! `fields` (not exactly 8 fields), `name` (`Compound::new`), `inchikey`, `cid` (not a whole
//! number greater than 0; `Compound::new` gives the names), `form` (not a name above), `tmin`
//! (not a number, not finite or not greater than 0), `tmax` (not a number, not finite or not
//! greater than `tmin`), `coefficients` (a count other than the count of the form, or an entry
//! that is not a finite number). Numbers are read with `str::parse::<f64>`.
//!
//! `record_eval` checks `t` `positive` and in `[tmin, tmax]` (else `invalid("t", ..)`), then
//! calls the function of the form with `T = f64` (`crate::vapor`, `crate::dippr`,
//! `crate::nasa`) and rounds its result with `crate::error::value`. Errors of that function pass
//! through.
//!
//! Fixture layout: `tests/fixtures/records.tsv` holds the line of each record id; the case of a
//! row has the field `record` (its id). `parse_record` rows: outputs `[tmin, tmax, c0, c1, ..]`;
//! `record_eval` rows: column `t`, output 0. A test reads `records.tsv` itself (std).
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).
