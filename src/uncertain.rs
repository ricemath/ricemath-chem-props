//! Numbers with an uncertainty: the types and the propagation engine of the `_u` functions.
//!
//! A plain call needs none of this. A `_u` call takes one [`Measured`] (value, standard
//! deviation) for each real input, in the order of the plain function, and returns an
//! [`Uncertain`] result whose value has the same bits as the plain result. The `_propagate`
//! form takes arrays and an optional correlation matrix and also returns the gradient.
//!
//! Output variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`.
//! A `std_dev` of 0 is an exact input. A nominal value within 2 standard deviations of the
//! range of an input gives the result with a `near_limit` warning. A point where the slope of
//! the output is infinite, or a pole within 2 standard deviations, gives an unavailable
//! result with a reason; the library never returns an infinite or NaN `std_dev`.

use core::fmt;

use crate::error::Error;
use crate::float::Float;

/// One measured number: a value and its standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// Makes a measured number. The value is not checked here: the function that receives it
    /// checks the range, as the plain call does.
    ///
    /// # Usage
    ///
    /// Give the value and its standard deviation in the unit of the value.
    ///
    /// # Errors
    ///
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::uncertain::Measured;
    /// assert!(Measured::new(1.0_f64, -1.0).is_err());
    /// assert_eq!(Measured::new(1.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`Measured::exact`]
    ///
    /// # See also
    ///
    /// [`Measured::exact`]
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        let s = std_dev.to_f64();
        if s.is_finite() && s >= 0.0 {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: `std_dev` 0.
    ///
    /// # Usage
    ///
    /// Use it for an input that has no uncertainty.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`Measured::new`]
    ///
    /// # See also
    ///
    /// [`Measured::new`]
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::from_f64(0.0),
        }
    }

    /// The value.
    ///
    /// # Usage
    ///
    /// Read the nominal value of the measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`Measured::std_dev`]
    ///
    /// # See also
    ///
    /// [`Measured::std_dev`]
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation of the measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`Measured::value`]
    ///
    /// # See also
    ///
    /// [`Measured::value`]
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// Nominal +/- 2 standard deviations of an input leaves its range.
    NearLimit,
}

/// A warning that names an input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// A result with its standard deviation and an optional warning.
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Uncertain<T> {
    /// The value (the same bits as the plain result).
    pub value: T,
    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Read the standard deviation of the measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_chem_props::uncertain::Measured;
    /// assert_eq!(Measured::new(2.0_f64, 0.5).unwrap().std_dev(), 0.5);
    /// ```
    ///
    /// # How it fits
    ///
    /// [`Measured::value`]
    ///
    /// # See also
    ///
    /// [`Measured::value`]
    pub std_dev: T,
    /// The warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct +/-, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// Why an uncertain call gave no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A `std_dev` is negative, infinite or NaN (`input` is empty when it is not known).
    BadStdDev {
        /// The input name.
        input: &'static str,
    },
    /// The correlation matrix is not valid.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The only output is unavailable.
    Unavailable(Unavailable),
    /// The plain call gave this error.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => u.fmt(f),
            Self::Plain(e) => e.fmt(f),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The full partial derivatives, also of an exact input.
    pub gradient: [T; N],
}

/// What a function says about the point, beyond the gradient.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Limits {
    /// The input whose range the point is near.
    pub(crate) warning: Option<&'static str>,
    /// A pole within 2 standard deviations: the reason.
    pub(crate) pole: Option<&'static str>,
}

/// The check of a point: values, standard deviations, correlation.
pub(crate) type LimitsFn<const N: usize> = fn([f64; N], [f64; N], [[f64; N]; N]) -> Limits;

/// The fixed description of one function for the engine.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Spec<const N: usize> {
    /// The input names, in the order of the signature.
    pub(crate) names: [&'static str; N],
    /// The reason when the slope of an input is not finite.
    pub(crate) noslope: [&'static str; N],
    /// The partial derivatives (infinite or NaN when there is no single finite slope).
    pub(crate) grad: fn([f64; N]) -> [f64; N],
    /// The warning and the pole check: values, standard deviations, correlation.
    pub(crate) limits: LimitsFn<N>,
}

/// How a call was made.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Call<'a, T, const N: usize> {
    /// The plain result for the same values.
    pub(crate) plain: Result<T, Error>,
    /// The values.
    pub(crate) x: [T; N],
    /// The standard deviations.
    pub(crate) u: [T; N],
    /// The correlation matrix.
    pub(crate) r: Option<&'a [[T; N]; N]>,
    /// True for `_propagate`: the full gradient is promised.
    pub(crate) full: bool,
}

fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|r| r.get(j)).copied().unwrap_or(0.0)
}

/// Checks symmetry, unit diagonal and positive semidefiniteness (tolerance 1e-9).
pub(crate) fn check_correlation<const N: usize>(r: &[[f64; N]; N]) -> Result<(), UncertainError> {
    let bad = |reason| Err(UncertainError::BadCorrelation { reason });
    let tol = 1e-9;
    for i in 0..N {
        if (at(r, i, i) - 1.0).abs() > tol {
            return bad("has a diagonal other than 1");
        }
        for j in 0..N {
            let v = at(r, i, j);
            if !v.is_finite() || v.abs() > 1.0 + tol {
                return bad("has an entry that is not in [-1, 1]");
            }
            if (v - at(r, j, i)).abs() > tol {
                return bad("is not symmetric");
            }
        }
    }
    // Cholesky with a tolerance: a pivot below -tol is negative; a pivot near 0 needs a zero column.
    let mut l = [[0.0_f64; N]; N];
    for j in 0..N {
        let mut d = at(r, j, j);
        for k in 0..j {
            d -= at(&l, j, k) * at(&l, j, k);
        }
        if d < -tol {
            return bad("is not positive semidefinite");
        }
        let piv = if d > tol { libm::sqrt(d) } else { 0.0 };
        for i in j..N {
            let mut s = at(r, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if piv == 0.0 {
                if s.abs() > 1e-6 {
                    return bad("is not positive semidefinite");
                }
            } else if let Some(c) = l.get_mut(i).and_then(|row| row.get_mut(j)) {
                *c = s / piv;
            }
        }
    }
    Ok(())
}

fn identity<const N: usize>() -> [[f64; N]; N] {
    let mut m = [[0.0_f64; N]; N];
    for (i, row) in m.iter_mut().enumerate() {
        if let Some(c) = row.get_mut(i) {
            *c = 1.0;
        }
    }
    m
}

fn to_f64<T: Float, const N: usize>(a: &[T; N]) -> [f64; N] {
    let mut o = [0.0_f64; N];
    for (d, s) in o.iter_mut().zip(a.iter()) {
        *d = s.to_f64();
    }
    o
}

/// The shared engine.
pub(crate) fn run<T: Float, const N: usize>(
    spec: &Spec<N>,
    call: &Call<'_, T, N>,
) -> Result<Propagated<T, N>, UncertainError> {
    let xs = to_f64(&call.x);
    let us = to_f64(&call.u);
    for (n, s) in spec.names.iter().zip(us.iter()) {
        if !(s.is_finite() && *s >= 0.0) {
            return Err(UncertainError::BadStdDev { input: n });
        }
    }
    let mut rm = identity::<N>();
    if let Some(rt) = call.r {
        for (d, s) in rm.iter_mut().zip(rt.iter()) {
            *d = to_f64(s);
        }
        check_correlation(&rm)?;
    }
    let value = call.plain?;
    let g = (spec.grad)(xs);
    let zero = T::from_f64(0.0);
    let mut out = Propagated {
        output: Uncertain {
            value,
            std_dev: zero,
            warning: None,
        },
        gradient: [zero; N],
    };
    let unavailable = |reason| UncertainError::Unavailable(Unavailable { reason });
    let any_u = us.iter().any(|s| *s > 0.0);
    for ((s, gi), ns) in us.iter().zip(g.iter()).zip(spec.noslope.iter()) {
        if !gi.is_finite() && (call.full || *s > 0.0) {
            return Err(unavailable(ns));
        }
    }
    for (d, gi) in out.gradient.iter_mut().zip(g.iter()) {
        *d = T::from_f64(if gi.is_finite() { *gi } else { 0.0 });
    }
    if !any_u {
        return Ok(out);
    }
    let lim = (spec.limits)(xs, us, rm);
    if let Some(reason) = lim.pole {
        return Err(unavailable(reason));
    }
    let mut var = 0.0_f64;
    for (i, (gi, si)) in g.iter().zip(us.iter()).enumerate() {
        for (j, (gj, sj)) in g.iter().zip(us.iter()).enumerate() {
            if *si > 0.0 && *sj > 0.0 {
                var += gi * gj * si * sj * at(&rm, i, j);
            }
        }
    }
    let sd = libm::sqrt(var.max(0.0));
    if !sd.is_finite() || !T::from_f64(sd).to_f64().is_finite() {
        return Err(unavailable("the std_dev is not finite"));
    }
    out.output.std_dev = T::from_f64(sd);
    out.output.warning = lim.warning.map(|input| Warning {
        kind: WarningKind::NearLimit,
        input,
    });
    Ok(out)
}

/// Runs a `_u` call: values and standard deviations from the measured inputs, no correlation.
pub(crate) fn run_u<T: Float, const N: usize>(
    spec: &Spec<N>,
    plain: Result<T, Error>,
    m: [Measured<T>; N],
) -> Result<Uncertain<T>, UncertainError> {
    let call = Call {
        plain,
        x: m.map(|a| a.value()),
        u: m.map(|a| a.std_dev()),
        r: None,
        full: false,
    };
    run(spec, &call).map(|p| p.output)
}

/// Runs a `_propagate` call.
pub(crate) fn run_propagate<T: Float, const N: usize>(
    spec: &Spec<N>,
    plain: Result<T, Error>,
    x: [T; N],
    u: [T; N],
    r: Option<&[[T; N]; N]>,
) -> Result<Propagated<T, N>, UncertainError> {
    run(
        spec,
        &Call {
            plain,
            x,
            u,
            r,
            full: true,
        },
    )
}

/// The standard deviation of the linear combination `sum c[i] x[i]` with the correlation `r`.
pub(crate) fn lin_sd<const N: usize>(c: &[f64; N], u: [f64; N], r: [[f64; N]; N]) -> f64 {
    let mut v = 0.0;
    for (i, (ci, ui)) in c.iter().zip(u.iter()).enumerate() {
        for (j, (cj, uj)) in c.iter().zip(u.iter()).enumerate() {
            v += ci * cj * ui * uj * at(&r, i, j);
        }
    }
    libm::sqrt(v.max(0.0))
}

/// True when `x - 2 u` is below `lo` (a lower limit) or `x + 2 u` is above `hi`.
pub(crate) fn near(x: f64, u: f64, lo: f64, hi: f64) -> bool {
    x - 2.0 * u < lo || x + 2.0 * u > hi
}

#[cfg(test)]
mod tests {
    use super::{Measured, Uncertain, UncertainError, check_correlation};
    use core::fmt::Write;

    struct Buf([u8; 96], usize);
    impl Write for Buf {
        fn write_str(&mut self, s: &str) -> core::fmt::Result {
            let b = s.as_bytes();
            self.0[self.1..self.1 + b.len()].copy_from_slice(b);
            self.1 += b.len();
            Ok(())
        }
    }
    fn shown(d: &dyn core::fmt::Display) -> Buf {
        let mut out = Buf([0; 96], 0);
        write!(out, "{d}").unwrap();
        out
    }
    fn is(b: &Buf, want: &str) -> bool {
        core::str::from_utf8(&b.0[..b.1]) == Ok(want)
    }

    #[test]
    fn std_dev_checks_and_display() {
        assert!(Measured::new(1.0_f64, f64::NAN).is_err());
        assert!(Measured::new(1.0_f64, f64::INFINITY).is_err());
        assert_eq!(Measured::<f64>::exact(2.0).std_dev(), 0.0);
        let e = UncertainError::BadStdDev { input: "" };
        assert!(is(&shown(&e), "std_dev is negative, infinite or NaN"));
        let u = Uncertain {
            value: 1.0_f64,
            std_dev: 0.5,
            warning: None,
        };
        assert!(is(&shown(&u), "1 +/- 0.5"));
    }

    #[test]
    fn correlation_checks() {
        assert!(check_correlation(&[[1.0, 0.5], [0.5, 1.0]]).is_ok());
        assert!(check_correlation(&[[1.0, 1.0], [1.0, 1.0]]).is_ok());
        assert!(check_correlation(&[[1.0, 0.5], [0.4, 1.0]]).is_err());
        assert!(check_correlation(&[[2.0, 0.0], [0.0, 1.0]]).is_err());
        assert!(check_correlation(&[[1.0, 0.9, -0.9], [0.9, 1.0, 0.9], [-0.9, 0.9, 1.0]]).is_err());
    }
}
