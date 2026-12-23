//! A loader for caller coefficient records: one text line per record, checked, then evaluated.
//!
//! Status: implemented. Row `USER-COEFFICIENT-LOADER` writes this module and its test file `tests/loader.rs`, and sets
//! `status: implemented` in `spec/loader.yaml`.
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

use crate::compound::Compound;
use crate::error::{Error, finite, invalid, positive, value};
use crate::float::Float;
use crate::uncertain::{
    Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, WarningKind,
    check_correlation, near,
};
use crate::{dippr, nasa, vapor};

/// The caller's correlation, with coefficients and units listed in the module documentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Form {
    /// Antoine pressure, `10^(a - b/(t + c))`.
    Antoine,
    /// Wagner pressure with exponents 1, 1.5, 2.5, 5.
    Wagner25,
    /// Wagner pressure with exponents 1, 1.5, 3, 6.
    Wagner36,
    /// DIPPR polynomial form 100.
    Dippr100,
    /// DIPPR exponential form 101.
    Dippr101,
    /// DIPPR rational power form 102.
    Dippr102,
    /// DIPPR inverse-power form 104.
    Dippr104,
    /// DIPPR density form 105.
    Dippr105,
    /// DIPPR reduced-temperature power form 106.
    Dippr106,
    /// DIPPR hyperbolic heat-capacity form 107.
    Dippr107,
    /// Dimensionless NASA 7 heat capacity, `cp/R`.
    Nasa7,
    /// Shomate heat capacity in J/(mol K).
    Shomate,
}

/// A borrowed caller record; temperatures are in K and coefficients use the form's units.
///
/// [`parse_record`] checks the fields. Evaluation applies the selected form's formula and
/// input rules; the caller supplies all coefficients, with no embedded property data.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Record<'a> {
    /// The checked compound key, borrowing the input line.
    pub compound: Compound<'a>,
    /// The caller's property description and units, borrowing the input line.
    pub property: &'a str,
    /// The correlation to evaluate.
    pub form: Form,
    /// The inclusive lower temperature bound in K.
    pub tmin: f64,
    /// The inclusive upper temperature bound in K, greater than `tmin`.
    pub tmax: f64,
    /// The coefficients in form order, with unused entries zero.
    pub coefficients: [f64; 8],
    /// The number of coefficients used by the form.
    pub count: usize,
}

/// Parses eight semicolon-separated fields, borrowing text and reading numbers as `f64`.
///
/// Blank and comment lines return `None`. Temperatures are in K; coefficients and output
/// units follow the selected formula in the module documentation. Field whitespace is ignored.
///
/// # Usage
///
/// Parse a caller-owned coefficient line, then evaluate within its temperature bounds.
///
/// # Errors
///
/// [`Error::InvalidInput`] in order: `fields`, `name`, `inchikey`, `cid`, `form`, `tmin`,
/// `tmax`, `coefficients`. Bounds must be finite with `0 < tmin < tmax`; coefficients must
/// be finite and have exactly the form's count. Compound keys follow [`Compound::new`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::loader::{parse_record, record_eval};
/// // Invented test coefficients, not property data.
/// let r = parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0")
///     .unwrap().unwrap();
/// assert!((record_eval(&r, 300.0_f64).unwrap() - 152.0).abs() <= f64::EPSILON * 152.0);
/// ```
///
/// # How it fits
///
/// Read your file line by line and call this function on each line. Then call [`record_eval`] on each record. [`Compound::new`] makes the key inside the record, and [`is_inchikey`](crate::is_inchikey) checks the `InChIKey`. Read about the [PubChem](https://en.wikipedia.org/wiki/PubChem).
///
/// # See also
///
/// [`record_eval`] for a related calculation.
pub fn parse_record<'a>(line: &'a str) -> Result<Option<Record<'a>>, Error> {
    let line: &'a str = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(None);
    }
    let mut fields = line.split(';').map(str::trim);
    let first = core::array::from_fn::<_, 8, _>(|_| fields.next());
    let [
        Some(name),
        Some(key),
        Some(cid),
        Some(property),
        Some(form),
        Some(tmin),
        Some(tmax),
        Some(coef),
    ] = first
    else {
        return Err(invalid("fields", "must have exactly eight fields"));
    };
    if fields.next().is_some() {
        return Err(invalid("fields", "must have exactly eight fields"));
    }
    let inchikey = (!key.is_empty()).then_some(key);
    Compound::new(name, inchikey, None)?;
    let cid = if cid.is_empty() {
        None
    } else {
        Some(
            cid.parse::<u64>()
                .map_err(|_| invalid("cid", "must be a positive whole number"))?,
        )
    };
    let compound = Compound::new(name, inchikey, cid)?;
    let (form, count) = match form {
        "antoine" => (Form::Antoine, 3),
        "wagner25" => (Form::Wagner25, 6),
        "wagner36" => (Form::Wagner36, 6),
        "dippr100" => (Form::Dippr100, 5),
        "dippr101" => (Form::Dippr101, 5),
        "dippr102" => (Form::Dippr102, 4),
        "dippr104" => (Form::Dippr104, 5),
        "dippr105" => (Form::Dippr105, 4),
        "dippr106" => (Form::Dippr106, 6),
        "dippr107" => (Form::Dippr107, 5),
        "nasa7" => (Form::Nasa7, 7),
        "shomate" => (Form::Shomate, 8),
        _ => return Err(invalid("form", "unknown form")),
    };
    let number = |name, text: &str| {
        text.parse::<f64>()
            .map_err(|_| invalid(name, "must be a number"))
    };
    let tmin = positive("tmin", number("tmin", tmin)?)?;
    let tmax = finite("tmax", number("tmax", tmax)?)?;
    if tmax <= tmin {
        return Err(invalid("tmax", "must be greater than tmin"));
    }
    let mut coefficients = [0.0; 8];
    let mut entries = coef.split_whitespace();
    for slot in coefficients.iter_mut().take(count) {
        let text = entries
            .next()
            .ok_or_else(|| invalid("coefficients", "too few coefficients"))?;
        *slot = finite("coefficients", number("coefficients", text)?)?;
    }
    if entries.next().is_some() {
        return Err(invalid("coefficients", "too many coefficients"));
    }
    Ok(Some(Record {
        compound,
        property,
        form,
        tmin,
        tmax,
        coefficients,
        count,
    }))
}

/// Evaluates the record's formula in `f64`, then rounds once to `T`.
///
/// `t` is finite and positive in K and must be in `[tmin, tmax]`. The selected form's
/// coefficient rules apply. Results use caller coefficient units, except NASA 7 (`cp/R`)
/// and Shomate (`cp` in J/(mol K)); see the module documentation for the dispatch.
///
/// # Usage
///
/// Parse a caller-owned coefficient line, then evaluate within its temperature bounds.
///
/// # Errors
///
/// [`Error::InvalidInput`] for invalid or out-of-range `t`, then errors from the form.
/// [`Error::NoValue`] for a result outside the output type's finite normal range, except zero.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::loader::{parse_record, record_eval};
/// // Invented coefficients, not property data.
/// let record = parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0")
///     .unwrap().unwrap();
/// assert!(record_eval(&record, 300.0_f64).unwrap().is_finite());
/// ```
///
/// # How it fits
///
/// It is the second half of the loader. The forms call [`antoine_pressure`](crate::antoine_pressure), [`wagner_pressure`](crate::wagner_pressure), [`wagner36_pressure`](crate::wagner36_pressure), the DIPPR functions, [`nasa7_cp_r`](crate::nasa7_cp_r) and [`shomate_cp`](crate::shomate_cp).
///
/// # See also
///
/// [`parse_record`] for a related calculation.
pub fn record_eval<T: Float>(record: &Record<'_>, t: T) -> Result<T, Error> {
    let t = positive("t", t)?;
    if t < record.tmin || t > record.tmax {
        return Err(invalid("t", "must be in the record temperature range"));
    }
    let [a, b, c, d, e, f, g, h] = record.coefficients;
    let result = match record.form {
        Form::Antoine => vapor::antoine_pressure(a, b, c, t),
        Form::Wagner25 => vapor::wagner_pressure(&[a, b, c, d], e, f, t),
        Form::Wagner36 => vapor::wagner36_pressure(&[a, b, c, d], e, f, t),
        Form::Dippr100 => dippr::dippr_100(&[a, b, c, d, e], t),
        Form::Dippr101 => dippr::dippr_101(&[a, b, c, d, e], t),
        Form::Dippr102 => dippr::dippr_102(&[a, b, c, d], t),
        Form::Dippr104 => dippr::dippr_104(&[a, b, c, d, e], t),
        Form::Dippr105 => dippr::dippr_105(&[a, b, c, d], t),
        Form::Dippr106 => dippr::dippr_106(&[a, b, c, d, e], f, t),
        Form::Dippr107 => dippr::dippr_107(&[a, b, c, d, e], t),
        Form::Nasa7 => nasa::nasa7_cp_r(&[a, b, c, d, e, f, g], t),
        Form::Shomate => nasa::shomate_cp(&[a, b, c, d, e, f, g, h], t),
    }?;
    value(result)
}

/// The derivative of the value of `record` with respect to `t` and the limits of the range of
/// `t` that the form adds to `[tmin, tmax]`: `(slope, lowest, highest)`.
fn record_slope(record: &Record<'_>, t: f64) -> (f64, f64, f64) {
    let [a, b, c, d, e, f, _g, _h] = record.coefficients;
    let ln10 = core::f64::consts::LN_10;
    let (lo, hi) = (record.tmin, record.tmax);
    match record.form {
        Form::Antoine => {
            let dd = t + c;
            let p = libm::exp10(a - b / dd);
            (p * ln10 * b / (dd * dd), lo.max(-c), hi)
        }
        Form::Wagner25 | Form::Wagner36 => {
            let (e3, e4) = if record.form == Form::Wagner25 {
                (2.5, 5.0)
            } else {
                (3.0, 6.0)
            };
            let tau = (e - t) / e;
            let s = ((a * tau + b * libm::pow(tau, 1.5)) + c * libm::pow(tau, e3))
                + d * libm::pow(tau, e4);
            let ds = ((a + 1.5 * b * libm::sqrt(tau)) + (e3 * c) * libm::pow(tau, e3 - 1.0))
                + (e4 * d) * libm::pow(tau, e4 - 1.0);
            let p = f * libm::exp((e / t) * s);
            (p * (-(e / (t * t)) * s - ds / t), lo, hi.min(e))
        }
        Form::Dippr100 => (((4.0 * e * t + 3.0 * d) * t + 2.0 * c) * t + b, lo, hi),
        Form::Dippr101 => {
            let y = libm::exp(((a + b / t) + c * libm::log(t)) + d * libm::pow(t, e));
            (
                y * ((-b / (t * t) + c / t) + (d * e) * libm::pow(t, e - 1.0)),
                lo,
                hi,
            )
        }
        Form::Dippr102 => {
            let den = (1.0 + c / t) + d / (t * t);
            let dden = -c / (t * t) - (2.0 * d) / (t * t * t);
            let y = (a * libm::pow(t, b)) / den;
            (y * b / t - y * dden / den, lo, hi)
        }
        Form::Dippr104 => {
            let t2 = t * t;
            let t4 = t2 * t2;
            let t9 = t4 * t4 * t;
            (
                (((-b / t2 - (3.0 * c) / t4) - (8.0 * d) / t9) - (9.0 * e) / (t9 * t)),
                lo,
                hi,
            )
        }
        Form::Dippr105 => {
            let w = (c - t) / c;
            let y = a / libm::pow(b, 1.0 + libm::pow(w, d));
            (
                y * libm::log(b) * d * libm::pow(w, d - 1.0) / c,
                lo,
                hi.min(c),
            )
        }
        Form::Dippr106 => {
            let w = (f - t) / f;
            let tr = t / f;
            let ex = ((b + c * tr) + d * (tr * tr)) + e * (tr * tr * tr);
            let dex = ((c + 2.0 * d * tr) + 3.0 * e * (tr * tr)) / f;
            let y = a * libm::pow(w, ex);
            (y * (dex * libm::log(w) - ex / (f * w)), lo, hi.min(f))
        }
        Form::Dippr107 => {
            let u = c / t;
            let v = e / t;
            let sh = libm::sinh(u);
            let ch = libm::cosh(v);
            let (ru, dru) = if sh.is_infinite() {
                (0.0, 0.0)
            } else {
                (u / sh, (sh - u * libm::cosh(u)) / (sh * sh))
            };
            let (rv, drv) = if ch.is_infinite() {
                (0.0, 0.0)
            } else {
                (v / ch, (ch - v * libm::sinh(v)) / (ch * ch))
            };
            (
                b * (2.0 * ru * dru) * (-c / (t * t)) + d * (2.0 * rv * drv) * (-e / (t * t)),
                lo,
                hi,
            )
        }
        Form::Nasa7 => (((4.0 * e * t + 3.0 * d) * t + 2.0 * c) * t + b, lo, hi),
        Form::Shomate => {
            let s = t / 1000.0;
            (
                (b + s * (2.0 * c + 3.0 * s * d) - (2.0 * e) / (s * s * s)) / 1000.0,
                lo,
                hi,
            )
        }
    }
}

fn record_uncertain<T: Float>(
    record: &Record<'_>,
    x: T,
    u: T,
    r: Option<&[[T; 1]; 1]>,
    full: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let us = u.to_f64();
    if !(us.is_finite() && us >= 0.0) {
        return Err(UncertainError::BadStdDev { input: "t" });
    }
    if let Some([[rv]]) = r {
        check_correlation(&[[rv.to_f64()]])?;
    }
    let result = record_eval(record, x)?;
    let xs = x.to_f64();
    let (slope, lo, hi) = record_slope(record, xs);
    let zero = T::from_f64(0.0);
    let unavailable = |reason| UncertainError::Unavailable(Unavailable { reason });
    if !slope.is_finite() && (full || us > 0.0) {
        return Err(unavailable("the slope for input `t` is not finite here"));
    }
    let slope = if slope.is_finite() { slope } else { 0.0 };
    let mut out = Propagated {
        output: Uncertain {
            value: result,
            std_dev: zero,
            warning: None,
        },
        gradient: [T::from_f64(slope)],
    };
    if us > 0.0 {
        let sd = slope.abs() * us;
        if !sd.is_finite() || !T::from_f64(sd).to_f64().is_finite() {
            return Err(unavailable("the std_dev is not finite"));
        }
        out.output.std_dev = T::from_f64(sd);
        out.output.warning = near(xs, us, lo.max(0.0), hi).then_some(Warning {
            kind: WarningKind::NearLimit,
            input: "t",
        });
    }
    Ok(out)
}

/// Uncertain form of [`record_eval`]: the value of the record at a measured temperature
///
/// The record is fixed; only `t` is measured. The value has the same bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(t, std_dev)`. A warning `near_limit` names `t` when `t` is within 2
/// standard deviations of the range of the record, or of the range of its form (`t > 0`,
/// `t + c > 0` for Antoine, `t <= tc` for Wagner and DIPPR 106, `t <= C` for DIPPR 105). The
/// coefficients of the record are exact. See `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when the
/// slope is not finite and the std_dev is above 0; [`UncertainError::BadStdDev`].
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::loader::{parse_record, record_eval_u};
/// use ricemath_chem_props::uncertain::Measured;
/// // Invented test coefficients, not property data.
/// let rec = parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0").unwrap().unwrap();
/// let r = record_eval_u(&rec, Measured::new(300.0, 1.0).unwrap()).unwrap();
/// assert!((r.std_dev - 0.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`record_eval_propagate`] for the array form with the gradient.
///
/// # See also
///
/// [`record_eval_propagate`] for the array form with the gradient.
pub fn record_eval_u<T: Float>(
    record: &Record<'_>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    record_uncertain(record, t.value(), t.std_dev(), None, false).map(|p| p.output)
}

/// Lower-level form of [`record_eval_u`]: arrays of one value and one standard deviation, an
/// optional correlation matrix, and the gradient.
///
/// # Usage
///
/// `r` is the 1 by 1 correlation matrix (it must be `[[1.0]]` when given).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`],
/// [`UncertainError::Plain`], [`UncertainError::Unavailable`] when the slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::loader::{parse_record, record_eval_propagate};
/// // Invented test coefficients, not property data.
/// let rec = parse_record("example;;;cp;dippr100;200;400;2 0.5 0 0 0").unwrap().unwrap();
/// let p = record_eval_propagate(&rec, [300.0], [1.0], None).unwrap();
/// assert!((p.gradient[0] - 0.5).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// [`record_eval_u`] for the form with one measured number.
///
/// # See also
///
/// [`record_eval_u`] for the form with one measured number.
pub fn record_eval_propagate<T: Float>(
    record: &Record<'_>,
    x: [T; 1],
    u: [T; 1],
    r: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    let [xv] = x;
    let [uv] = u;
    record_uncertain(record, xv, uv, r, true)
}
