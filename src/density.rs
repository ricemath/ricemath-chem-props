//! Saturated liquid molar volume: Rackett (Spencer-Danner), Rackett with a reference point, COSTALD.
//!
//! Status: implemented. Row `RACKETT-AND-COSTALD` writes this module and its test file `tests/density.rs`, and sets
//! `status: implemented` in `spec/density.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the citations and the
//! routes):
//!
//! ```text
//! pub fn rackett_volume<T: Float>(tc: T, pc: T, zra: T, t: T) -> Result<T, Error>
//! pub fn rackett_volume_ref<T: Float>(tc: T, zra: T, t_ref: T, v_ref: T, t: T) -> Result<T, Error>
//! pub fn costald_volume<T: Float>(tc: T, v_star: T, omega: T, t: T) -> Result<T, Error>
//! ```
//!
//! Units: K, Pa, m^3/mol. `zra` is the Rackett compressibility factor; `v_star` the COSTALD
//! characteristic volume; `omega` the (SRK) acentric factor.
//!
//! Input rules, in the order of the signature: every argument `positive`, except `omega`
//! `finite`; then `t_ref` with `at_most("t_ref", t_ref, tc)` right after its own check, and `t`
//! with `at_most("t", t, tc)`; `costald_volume`: `t / tc` must be in `[0.25, 0.95]`, else
//! `invalid("t", ..)`.
//!
//! Method (`R = crate::GAS_CONSTANT`, `e = 2.0 / 7.0`):
//!
//! ```text
//! rackett_volume     = ((R tc) / pc) * pow(zra, 1 + pow(w, e)),   w = (tc - t) / tc
//! rackett_volume_ref = v_ref * pow(zra, pow(w, e) - pow(wr, e)),  wr = (tc - t_ref) / tc
//! costald_volume     = (v_star * v0) * (1 - omega * vd)
//!   tr = t / tc, w = (tc - t) / tc, w13 = libm::cbrt(w), tr2 = tr tr
//!   v0 = (((1 + a w13) + b (w13 w13)) + c w) + d (w13 w)
//!        a = -1.52816, b = 1.43907, c = -0.81446, d = 0.190454
//!   vd = (((e0 + e1 tr) + e2 tr2) + e3 (tr2 tr)) / (tr - 1.00001)
//!        e0 = -0.296123, e1 = 0.386914, e2 = -0.0427258, e3 = -0.0480645
//! ```
//!
//! Results through `value_positive`.
//!
//! Fixture layout: case fields named as the arguments, column `t`.
//!
//! Follow `src/vapor.rs` for the checks (the helpers of `crate::error`: `finite`, `positive`,
//! `finite_array`, `at_most`, `invalid`, `value`, `value_positive`), the loops without indexing,
//! the operation order and the docs. Every computation is in `f64` with `libm`; each sum adds its
//! terms from left to right and each term is computed in the order shown: the tolerance factors of
//! the fixtures were measured for this order with a float mirror (`tools/oracle/formulas.py`).
//! Every constant of a method is written exactly as shown (the decimal literal; `2/7` is the `f64`
//! quotient `2.0 / 7.0`).

use crate::error::{Error, at_most, finite, invalid, positive, value_positive};
use crate::float::Float;
use crate::uncertain::{
    Limits, Measured, Propagated, Spec, Uncertain, UncertainError, lin_sd, near, run_propagate,
    run_u,
};

/// Saturated liquid molar volume by Rackett (Spencer-Danner).
///
/// `v = (R tc / pc) zra^(1 + w^(2/7))`, where `w = (tc - t) / tc`.
/// Temperatures `tc` and `t` are in K, critical pressure `pc` in Pa, and the result
/// in m^3/mol. The Rackett factor `zra` is dimensionless. All inputs must be finite
/// and positive, with `t <= tc`.
///
/// # Usage
///
/// Use temperatures in K and caller parameters to obtain volume in m^3/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order.
/// [`Error::NoValue`] for a negative, nonfinite, or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::rackett_volume;
/// // Invented test inputs, not property data.
/// let v = rackett_volume(640.0_f64, 3.2e6, 0.27, 320.0).unwrap();
/// assert!(v > 0.00001 && v < 0.001);
/// ```
///
/// # How it fits
///
/// Use [`rackett_volume_ref`] when you know the volume at one temperature, and [`costald_volume`] when you have a characteristic volume. [`dippr_105`](crate::dippr_105) gives a liquid density from a fitted equation. Read about the [gas constant](https://en.wikipedia.org/wiki/Gas_constant).
///
/// # See also
///
/// [`rackett_volume_ref`] for a related calculation.
pub fn rackett_volume<T: Float>(tc: T, pc: T, zra: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let pc = positive("pc", pc)?;
    let zra = positive("zra", zra)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let w = (tc - t) / tc;
    value_positive(
        ((crate::GAS_CONSTANT * tc) / pc) * libm::pow(zra, 1.0 + libm::pow(w, 2.0 / 7.0)),
    )
}

/// Saturated liquid molar volume from a Rackett reference point.
///
/// `v = v_ref zra^(w^(2/7) - wr^(2/7))`, with `w = (tc - t) / tc` and
/// `wr = (tc - t_ref) / tc`. Temperatures are in K; `v_ref` and the result are
/// in m^3/mol; `zra` is dimensionless. All inputs must be finite and positive.
/// Both `t_ref` and `t` must be at most `tc`.
///
/// # Usage
///
/// Use temperatures in K and caller parameters to obtain volume in m^3/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order, checking
/// `t_ref <= tc` before `v_ref`. [`Error::NoValue`] for a negative, nonfinite,
/// or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::rackett_volume_ref;
/// // Invented inputs, not property data.
/// let value = rackett_volume_ref(
///     640.0_f64,
///     0.27,
///     320.0,
///     0.0001,
///     400.0,
/// ).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// Use [`rackett_volume`] when you have no measured volume. [`costald_volume`] is another way to get a liquid volume. Read about the [molar volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # See also
///
/// [`costald_volume`] for a related calculation.
pub fn rackett_volume_ref<T: Float>(tc: T, zra: T, t_ref: T, v_ref: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let zra = positive("zra", zra)?;
    let t_ref = at_most("t_ref", positive("t_ref", t_ref)?, tc)?;
    let v_ref = positive("v_ref", v_ref)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let w = (tc - t) / tc;
    let wr = (tc - t_ref) / tc;
    value_positive(v_ref * libm::pow(zra, libm::pow(w, 2.0 / 7.0) - libm::pow(wr, 2.0 / 7.0)))
}

/// Saturated liquid molar volume by COSTALD: `v = (v_star v0) (1 - omega vd)`.
///
/// `v0` and `vd` are the reduced-volume functions defined in the module method.
/// Critical temperature `tc` and temperature `t` are in K; characteristic volume
/// `v_star` and the result are in m^3/mol. The acentric factor `omega` is dimensionless.
/// All inputs must be finite; all except `omega` must be positive.
/// The reduced temperature must satisfy `0.25 <= t / tc <= 0.95`.
///
/// # Usage
///
/// Use temperatures in K and caller parameters to obtain volume in m^3/mol.
///
/// # Errors
///
/// [`Error::InvalidInput`] for the first invalid argument in signature order, including
/// `t` outside the reduced-temperature range. [`Error::NoValue`] for a negative,
/// nonfinite, or nonzero subnormal result in the output type.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::costald_volume;
/// // Invented inputs, not property data.
/// let value = costald_volume(640.0_f64, 0.0002, 0.2, 320.0).unwrap();
/// assert!(value.is_finite());
/// ```
///
/// # How it fits
///
/// It is an alternative to [`rackett_volume`] and [`rackett_volume_ref`]. Read about the [molar volume](https://en.wikipedia.org/wiki/Molar_volume).
///
/// # See also
///
/// [`rackett_volume`] for a related calculation.
pub fn costald_volume<T: Float>(tc: T, v_star: T, omega: T, t: T) -> Result<T, Error> {
    let tc = positive("tc", tc)?;
    let v_star = positive("v_star", v_star)?;
    let omega = finite("omega", omega)?;
    let t = at_most("t", positive("t", t)?, tc)?;
    let tr = t / tc;
    if !(0.25..=0.95).contains(&tr) {
        return Err(invalid("t", "t / tc must be in [0.25, 0.95]"));
    }
    let w = (tc - t) / tc;
    let w13 = libm::cbrt(w);
    let tr2 = tr * tr;
    let v0 =
        (((1.0 + -1.52816 * w13) + 1.43907 * (w13 * w13)) + -0.81446 * w) + 0.190_454 * (w13 * w);
    let vd = (((-0.296_123 + 0.386_914 * tr) + -0.042_725_8 * tr2) + -0.048_064_5 * (tr2 * tr))
        / (tr - 1.00001);
    value_positive((v_star * v0) * (1.0 - omega * vd))
}

// ---- uncertain forms ----

const E: f64 = 2.0 / 7.0;

/// `w^(2/7)` and its slope in `w`: infinite at `w = 0` (the critical edge).
fn pow_e(w: f64) -> (f64, f64) {
    if w > 0.0 {
        (libm::pow(w, E), E * libm::pow(w, E - 1.0))
    } else {
        (0.0, f64::INFINITY)
    }
}

/// `a * b`, with 0 when `a` is 0 (an exactly flat output has no infinite slope).
fn mul0(a: f64, b: f64) -> f64 {
    if a == 0.0 { 0.0 } else { a * b }
}

fn grad_rackett(x: [f64; 4]) -> [f64; 4] {
    let [tc, pc, zra, t] = x;
    let w = (tc - t) / tc;
    let (we, dwe) = pow_e(w);
    let p = 1.0 + we;
    let v = ((crate::GAS_CONSTANT * tc) / pc) * libm::pow(zra, p);
    let dv_dp = v * libm::log(zra);
    let dtc = v / tc + mul0(dv_dp, dwe * (t / (tc * tc)));
    let dt = mul0(dv_dp, dwe * (-1.0 / tc));
    [dtc, -v / pc, v * p / zra, dt]
}

fn limits_rackett(x: [f64; 4], u: [f64; 4], r: [[f64; 4]; 4]) -> Limits {
    let [tc, pc, zra, t] = x;
    let [utc, upc, uzra, ut] = u;
    let wsd = lin_sd(&[1.0, 0.0, 0.0, -1.0], u, r);
    let warning = if near(tc, utc, 0.0, f64::INFINITY) {
        Some("tc")
    } else if near(pc, upc, 0.0, f64::INFINITY) {
        Some("pc")
    } else if near(zra, uzra, 0.0, f64::INFINITY) {
        Some("zra")
    } else if near(t, ut, 0.0, f64::INFINITY) || tc - t - 2.0 * wsd < 0.0 {
        Some("t")
    } else {
        None
    };
    Limits {
        warning,
        pole: None,
    }
}

fn grad_ref(x: [f64; 5]) -> [f64; 5] {
    let [tc, zra, t_ref, v_ref, t] = x;
    let w = (tc - t) / tc;
    let wr = (tc - t_ref) / tc;
    let (we, dwe) = pow_e(w);
    let (wr_pow, dwr_pow) = pow_e(wr);
    let z = libm::pow(zra, we - wr_pow);
    let v = v_ref * z;
    let dv_de = v * libm::log(zra);
    let de_dt = dwe * (-1.0 / tc);
    let de_dtref = -(dwr_pow * (-1.0 / tc));
    let de_dtc = dwe * (t / (tc * tc)) - dwr_pow * (t_ref / (tc * tc));
    [
        mul0(dv_de, de_dtc),
        v_ref * (we - wr_pow) * libm::pow(zra, we - wr_pow - 1.0),
        mul0(dv_de, de_dtref),
        z,
        mul0(dv_de, de_dt),
    ]
}

fn limits_ref(x: [f64; 5], u: [f64; 5], r: [[f64; 5]; 5]) -> Limits {
    let [tc, zra, t_ref, v_ref, t] = x;
    let [utc, uzra, utr, uv, ut] = u;
    let wsd = lin_sd(&[1.0, 0.0, 0.0, 0.0, -1.0], u, r);
    let sd_ref = lin_sd(&[1.0, 0.0, -1.0, 0.0, 0.0], u, r);
    let warning = if near(tc, utc, 0.0, f64::INFINITY) {
        Some("tc")
    } else if near(zra, uzra, 0.0, f64::INFINITY) {
        Some("zra")
    } else if near(t_ref, utr, 0.0, f64::INFINITY) || tc - t_ref - 2.0 * sd_ref < 0.0 {
        Some("t_ref")
    } else if near(v_ref, uv, 0.0, f64::INFINITY) {
        Some("v_ref")
    } else if near(t, ut, 0.0, f64::INFINITY) || tc - t - 2.0 * wsd < 0.0 {
        Some("t")
    } else {
        None
    };
    Limits {
        warning,
        pole: None,
    }
}

/// The COSTALD reference volume `v0` and its derivative in `w = 1 - tr`.
fn v0_of(w: f64) -> (f64, f64) {
    let w13 = libm::cbrt(w);
    let v0 =
        (((1.0 + -1.52816 * w13) + 1.43907 * (w13 * w13)) + -0.81446 * w) + 0.190_454 * (w13 * w);
    let dv0 = -1.52816 / (3.0 * w13 * w13)
        + 1.43907 * 2.0 / (3.0 * w13)
        + -0.81446
        + 0.190_454 * 4.0 / 3.0 * w13;
    (v0, dv0)
}

/// `vd` and its derivative in `tr`.
fn vd_of(tr: f64) -> (f64, f64) {
    let tr2 = tr * tr;
    let n = ((-0.296_123 + 0.386_914 * tr) + -0.042_725_8 * tr2) + -0.048_064_5 * (tr2 * tr);
    let dn = 0.386_914 - 2.0 * 0.042_725_8 * tr - 3.0 * 0.048_064_5 * tr2;
    let den = tr - 1.00001;
    (n / den, (dn * den - n) / (den * den))
}

fn grad_costald(x: [f64; 4]) -> [f64; 4] {
    let [tc, v_star, omega, t] = x;
    let tr = t / tc;
    let (v0, dv0) = v0_of((tc - t) / tc);
    let (vd, dvd) = vd_of(tr);
    let f = 1.0 - omega * vd;
    let dv_dtr = v_star * (-dv0 * f - v0 * omega * dvd);
    [
        dv_dtr * (-t / (tc * tc)),
        v0 * f,
        -v_star * v0 * vd,
        dv_dtr / tc,
    ]
}

fn limits_costald(x: [f64; 4], u: [f64; 4], r: [[f64; 4]; 4]) -> Limits {
    let [tc, v_star, _omega, t] = x;
    let [utc, uvs, _uo, ut] = u;
    let tr = t / tc;
    let sd = lin_sd(&[-t / (tc * tc), 0.0, 0.0, 1.0 / tc], u, r);
    let warning = if near(tc, utc, 0.0, f64::INFINITY) {
        Some("tc")
    } else if near(v_star, uvs, 0.0, f64::INFINITY) {
        Some("v_star")
    } else if near(tr, sd, 0.25, 0.95) || near(t, ut, 0.0, f64::INFINITY) {
        Some("t")
    } else {
        None
    };
    Limits {
        warning,
        pole: None,
    }
}

const RACKETT_VOLUME_SPEC: Spec<4> = Spec {
    names: ["tc", "pc", "zra", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `pc` is not finite here",
        "the slope for input `zra` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_rackett,
    limits: limits_rackett,
};

/// Uncertain form of [`rackett_volume`]: saturated liquid volume, m^3/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range is within 2 standard deviations. See
/// `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the slope is not finite or a pole is within 2 standard deviations.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::density::rackett_volume_u;
/// // Invented inputs, not property data.
/// let m = |v: f64, s: f64| Measured::new(v, s).unwrap();
/// let r = rackett_volume_u(
///     m(500.0, 1.0), m(4.0e6, 1.0e4),
///     m(0.27, 0.002), m(300.0, 1.0),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`rackett_volume_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`rackett_volume_propagate`] for arrays, correlation and the gradient.
pub fn rackett_volume_u<T: Float>(
    tc: Measured<T>,
    pc: Measured<T>,
    zra: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &RACKETT_VOLUME_SPEC,
        rackett_volume(tc.value(), pc.value(), zra.value(), t.value()),
        [tc, pc, zra, t],
    )
}

/// Lower-level form of [`rackett_volume_u`]: arrays of values and standard deviations, an optional
/// correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] when any slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::rackett_volume_propagate;
/// // Invented inputs, not property data.
/// let p = rackett_volume_propagate(
///     [500.0, 4.0e6, 0.27, 300.0],
///     [1.0, 1.0e4, 0.002, 1.0],
///     None,
/// ).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`rackett_volume_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`rackett_volume_u`] for the form with one measured number per input.
pub fn rackett_volume_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &RACKETT_VOLUME_SPEC,
        rackett_volume(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

const RACKETT_VOLUME_REF_SPEC: Spec<5> = Spec {
    names: ["tc", "zra", "t_ref", "v_ref", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `zra` is not finite here",
        "the slope for input `t_ref` is not finite here",
        "the slope for input `v_ref` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_ref,
    limits: limits_ref,
};

/// Uncertain form of [`rackett_volume_ref`]: saturated liquid volume from a reference volume, m^3/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range is within 2 standard deviations. See
/// `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the slope is not finite or a pole is within 2 standard deviations.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::density::rackett_volume_ref_u;
/// // Invented inputs, not property data.
/// let r = rackett_volume_ref_u(
///     Measured::new(500.0, 1.0).unwrap(),
///     Measured::new(0.27, 0.002).unwrap(),
///     Measured::new(290.0, 0.5).unwrap(),
///     Measured::new(1.0e-4, 1.0e-6).unwrap(),
///     Measured::new(350.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`rackett_volume_ref_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`rackett_volume_ref_propagate`] for arrays, correlation and the gradient.
pub fn rackett_volume_ref_u<T: Float>(
    tc: Measured<T>,
    zra: Measured<T>,
    t_ref: Measured<T>,
    v_ref: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &RACKETT_VOLUME_REF_SPEC,
        rackett_volume_ref(
            tc.value(),
            zra.value(),
            t_ref.value(),
            v_ref.value(),
            t.value(),
        ),
        [tc, zra, t_ref, v_ref, t],
    )
}

/// Lower-level form of [`rackett_volume_ref_u`]: arrays of values and standard deviations, an optional
/// correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] when any slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::rackett_volume_ref_propagate;
/// // Invented inputs, not property data.
/// let p = rackett_volume_ref_propagate(
///     [500.0, 0.27, 290.0, 1.0e-4, 350.0],
///     [1.0, 0.002, 0.5, 1.0e-6, 1.0],
///     None,
/// ).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`rackett_volume_ref_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`rackett_volume_ref_u`] for the form with one measured number per input.
pub fn rackett_volume_ref_propagate<T: Float>(
    x: [T; 5],
    u: [T; 5],
    r: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let [xv0, xv1, xv2, xv3, xv4] = x;
    run_propagate(
        &RACKETT_VOLUME_REF_SPEC,
        rackett_volume_ref(xv0, xv1, xv2, xv3, xv4),
        x,
        u,
        r,
    )
}

const COSTALD_VOLUME_SPEC: Spec<4> = Spec {
    names: ["tc", "v_star", "omega", "t"],
    noslope: [
        "the slope for input `tc` is not finite here",
        "the slope for input `v_star` is not finite here",
        "the slope for input `omega` is not finite here",
        "the slope for input `t` is not finite here",
    ],
    grad: grad_costald,
    limits: limits_costald,
};

/// Uncertain form of [`costald_volume`]: saturated liquid volume, m^3/mol
///
/// One [`Measured`] for each input, in the order of the plain function. The value has the same
/// bits as the plain result.
///
/// # Usage
///
/// Use `Measured::new(value, std_dev)` for each input, or `Measured::exact(value)`. A warning
/// `near_limit` names an input whose range is within 2 standard deviations. See
/// `docs/uncertainty-scope.md` for the limits.
///
/// # Errors
///
/// [`UncertainError::Plain`] when the plain call fails; [`UncertainError::Unavailable`] when
/// the slope is not finite or a pole is within 2 standard deviations.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::uncertain::Measured;
/// use ricemath_chem_props::density::costald_volume_u;
/// // Invented inputs, not property data.
/// let r = costald_volume_u(
///     Measured::new(500.0, 1.0).unwrap(),
///     Measured::new(1.0e-4, 1.0e-6).unwrap(),
///     Measured::new(0.3, 0.01).unwrap(),
///     Measured::new(300.0, 1.0).unwrap(),
/// ).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`costald_volume_propagate`] for arrays, correlation and the gradient.
///
/// # See also
///
/// [`costald_volume_propagate`] for arrays, correlation and the gradient.
pub fn costald_volume_u<T: Float>(
    tc: Measured<T>,
    v_star: Measured<T>,
    omega: Measured<T>,
    t: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    run_u(
        &COSTALD_VOLUME_SPEC,
        costald_volume(tc.value(), v_star.value(), omega.value(), t.value()),
        [tc, v_star, omega, t],
    )
}

/// Lower-level form of [`costald_volume_u`]: arrays of values and standard deviations, an optional
/// correlation matrix, and the full gradient (also of an exact input).
///
/// # Usage
///
/// `r` is the correlation matrix (identity when `None`).
///
/// # Errors
///
/// [`UncertainError::BadStdDev`], [`UncertainError::BadCorrelation`] (not symmetric, diagonal
/// other than 1, not positive semidefinite), [`UncertainError::Plain`],
/// [`UncertainError::Unavailable`] when any slope is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_chem_props::density::costald_volume_propagate;
/// // Invented inputs, not property data.
/// let p = costald_volume_propagate(
///     [500.0, 1.0e-4, 0.3, 300.0],
///     [1.0, 1.0e-6, 0.01, 1.0],
///     None,
/// ).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # How it fits
///
/// [`costald_volume_u`] for the form with one measured number per input.
///
/// # See also
///
/// [`costald_volume_u`] for the form with one measured number per input.
pub fn costald_volume_propagate<T: Float>(
    x: [T; 4],
    u: [T; 4],
    r: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    let [xv0, xv1, xv2, xv3] = x;
    run_propagate(
        &COSTALD_VOLUME_SPEC,
        costald_volume(xv0, xv1, xv2, xv3),
        x,
        u,
        r,
    )
}

#[rustfmt::skip]
#[path = "generated/density.rs"]
mod forms;
pub use forms::*;
