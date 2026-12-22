//! The public functions of the ctypes package, with the same names and parameter names, in an
//! f64 form and an `_f32` form, grouped by source module.
//!
//! An argument is converted while the GIL is held, as the ctypes layer converts it: a real goes
//! through `float()`, a fixed array must have exactly its length, and a slice is read through the
//! buffer protocol when its item type is the type of the form, else item by item. The pure math
//! then runs with the GIL released.

use core::panic::AssertUnwindSafe;

use pyo3::buffer::{Element, PyBuffer};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use ricemath_chem_props::loader::{Form, Record as CoreRecord};
use ricemath_chem_props::{Compound, Error, Float};

use crate::{PANIC, PANIC_REASON, status_error, status_of};

/// The form codes of the C record, in the core order (0 `antoine` to 11 `shomate`).
const FORMS: [Form; 12] = [
    Form::Antoine,
    Form::Wagner25,
    Form::Wagner36,
    Form::Dippr100,
    Form::Dippr101,
    Form::Dippr102,
    Form::Dippr104,
    Form::Dippr105,
    Form::Dippr106,
    Form::Dippr107,
    Form::Nasa7,
    Form::Shomate,
];

/// A real type of a function form: f64 or f32.
trait Real: Float + Element + Send + Copy {
    /// Converts one Python number as `float()` and the ctypes real type do.
    fn one(value: &Bound<'_, PyAny>) -> PyResult<Self>;
}

impl Real for f64 {
    fn one(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<f64>()
    }
}

impl Real for f32 {
    fn one(value: &Bound<'_, PyAny>) -> PyResult<Self> {
        value.extract::<f32>()
    }
}

/// Reads a sequence of reals: the buffer protocol when the item type matches, else item by item.
fn many<T: Real>(value: &Bound<'_, PyAny>) -> PyResult<Vec<T>> {
    let count = value.len()?;
    if let Ok(buffer) = PyBuffer::<T>::get(value) {
        if let Ok(items) = buffer.to_vec(value.py()) {
            return Ok(items);
        }
    }
    let mut items = Vec::with_capacity(count);
    for item in value.try_iter()? {
        items.push(T::one(&item?)?);
    }
    Ok(items)
}

/// Reads exactly `N` reals; another length raises `ValueError`, as in the ctypes layer.
fn fixed<T: Real, const N: usize>(value: &Bound<'_, PyAny>, name: &str) -> PyResult<[T; N]> {
    let items = many::<T>(value)?;
    let found = items.len();
    <[T; N]>::try_from(items).map_err(|_| {
        PyValueError::new_err(format!("{name} needs exactly {N} elements, got {found}"))
    })
}

/// Python parameters of a function, each with the number of C parameters it stands for: two
/// (pointer and length) for a slice, one for any other kind.
type Params = [(&'static str, usize)];

/// Returns the C status of `error` for a function with parameters `params`: an invalid input
/// carries the C position `p` of its parameter as `256 * (p + 1) + kind`, as in the C library.
fn located_status(error: &Error, params: &Params) -> (i32, &'static str, &'static str) {
    let (status, name, reason) = status_of(error);
    if status != 1 {
        return (status, name, reason);
    }
    let mut first = 0_usize;
    for &(param, width) in params {
        if param == name {
            let located = i32::try_from(first)
                .ok()
                .and_then(|p| p.checked_add(1)?.checked_mul(256)?.checked_add(status));
            return (located.unwrap_or(status), name, reason);
        }
        first = first.saturating_add(width);
    }
    (status, name, reason)
}

/// Runs the pure math `call` with the GIL released; a core error becomes its exception class
/// with the C status for `params`, and a panic becomes `PanicError`.
fn run<T: Send>(
    py: Python<'_>,
    params: &Params,
    call: impl FnOnce() -> Result<T, Error> + Send,
) -> PyResult<T> {
    match py.detach(|| std::panic::catch_unwind(AssertUnwindSafe(call))) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => {
            let (status, name, reason) = located_status(&error, params);
            Err(status_error(py, status, name, reason))
        }
        Err(_) => Err(status_error(py, PANIC, "", PANIC_REASON)),
    }
}

/// Converts the argument `$p` of kind `$k` (`r` real, `s` slice, `N` array of N) to `$t`.
macro_rules! convert {
    (r, $t:ty, $p:ident) => {
        <$t as Real>::one($p)?
    };
    (s, $t:ty, $p:ident) => {
        many::<$t>($p)?
    };
    ($n:literal, $t:ty, $p:ident) => {
        fixed::<$t, $n>($p, stringify!($p))?
    };
}

/// The number of C parameters of an argument of kind `$k`: two for a slice, else one.
macro_rules! width {
    (s) => {
        2
    };
    ($k:tt) => {
        1
    };
}

/// Passes a converted argument of kind `$k` to the core function.
macro_rules! pass {
    (r, $p:ident) => {
        $p
    };
    ($k:tt, $p:ident) => {
        &$p
    };
}

/// Selects module-local expansion functions or the established crate-root functions.
macro_rules! core_function {
    (wagner_temperature) => { ricemath_chem_props::inverse::wagner_temperature };
    (wagner36_temperature) => { ricemath_chem_props::inverse::wagner36_temperature };
    (dippr_100_temperature) => { ricemath_chem_props::inverse::dippr_100_temperature };
    (dippr_101_temperature) => { ricemath_chem_props::inverse::dippr_101_temperature };
    (dippr_102_temperature) => { ricemath_chem_props::inverse::dippr_102_temperature };
    (dippr_104_temperature) => { ricemath_chem_props::inverse::dippr_104_temperature };
    (dippr_105_temperature) => { ricemath_chem_props::inverse::dippr_105_temperature };
    (dippr_106_temperature) => { ricemath_chem_props::inverse::dippr_106_temperature };
    (dippr_107_temperature) => { ricemath_chem_props::inverse::dippr_107_temperature };
    (kay_tc) => { ricemath_chem_props::mixture::kay_tc };
    (kay_pc) => { ricemath_chem_props::mixture::kay_pc };
    (kay_omega) => { ricemath_chem_props::mixture::kay_omega };
    (lorentz_sigma) => { ricemath_chem_props::mixture::lorentz_sigma };
    (berthelot_epsilon) => { ricemath_chem_props::mixture::berthelot_epsilon };
    ($name:ident) => { ricemath_chem_props::$name };
}

/// Defines the f64 and f32 forms of each core function and `add_numeric`, which adds them.
macro_rules! functions {
    ($($name:ident $name32:ident ($($p:ident : $k:tt),+);)*) => {
        $(
            #[doc = concat!("Core `", stringify!($name), "` in f64; raises the class of a core error.")]
            #[pyfunction]
            #[pyo3(signature = ($($p),+))]
            fn $name(py: Python<'_>, $($p: &Bound<'_, PyAny>),+) -> PyResult<f64> {
                $(let $p = convert!($k, f64, $p);)+
                run(py, &[$((stringify!($p), width!($k))),+], move || core_function!($name)($(pass!($k, $p)),+))
            }

            #[doc = concat!("Core `", stringify!($name), "` in f32; raises the class of a core error.")]
            #[pyfunction]
            #[pyo3(signature = ($($p),+))]
            fn $name32(py: Python<'_>, $($p: &Bound<'_, PyAny>),+) -> PyResult<f32> {
                $(let $p = convert!($k, f32, $p);)+
                run(py, &[$((stringify!($p), width!($k))),+], move || core_function!($name)($(pass!($k, $p)),+))
            }
        )*

        /// Adds the f64 and f32 forms of every numeric function to `module`.
        fn add_numeric(module: &Bound<'_, PyModule>) -> PyResult<()> {
            $(
                module.add_function(wrap_pyfunction!($name, module)?)?;
                module.add_function(wrap_pyfunction!($name32, module)?)?;
            )*
            Ok(())
        }
    };
}

functions! {
    wagner_temperature wagner_temperature_f32 (coef: 4, tc: r, pc: r, p: r, t_lo: r, t_hi: r);
    wagner36_temperature wagner36_temperature_f32 (coef: 4, tc: r, pc: r, p: r, t_lo: r, t_hi: r);
    dippr_100_temperature dippr_100_temperature_f32 (c: 5, y: r, t_lo: r, t_hi: r);
    dippr_101_temperature dippr_101_temperature_f32 (c: 5, y: r, t_lo: r, t_hi: r);
    dippr_102_temperature dippr_102_temperature_f32 (c: 4, y: r, t_lo: r, t_hi: r);
    dippr_104_temperature dippr_104_temperature_f32 (c: 5, y: r, t_lo: r, t_hi: r);
    dippr_105_temperature dippr_105_temperature_f32 (c: 4, y: r, t_lo: r, t_hi: r);
    dippr_106_temperature dippr_106_temperature_f32 (c: 5, tc: r, y: r, t_lo: r, t_hi: r);
    dippr_107_temperature dippr_107_temperature_f32 (c: 5, y: r, t_lo: r, t_hi: r);
    kay_tc kay_tc_f32 (x: s, tc: s);
    kay_pc kay_pc_f32 (x: s, pc: s);
    kay_omega kay_omega_f32 (x: s, omega: s);
    lorentz_sigma lorentz_sigma_f32 (sigma_i: r, sigma_j: r);
    berthelot_epsilon berthelot_epsilon_f32 (eps_i: r, eps_j: r, k_ij: r);
    // constantinou_gani
    cg_tc cg_tc_f32 (sum: r);
    cg_pc cg_pc_f32 (sum: r);
    cg_vc cg_vc_f32 (sum: r);
    cg_tb cg_tb_f32 (sum: r);
    cg_tm cg_tm_f32 (sum: r);
    cg_omega cg_omega_f32 (sum: r);
    // density
    rackett_volume rackett_volume_f32 (tc: r, pc: r, zra: r, t: r);
    rackett_volume_ref rackett_volume_ref_f32 (tc: r, zra: r, t_ref: r, v_ref: r, t: r);
    costald_volume costald_volume_f32 (tc: r, v_star: r, omega: r, t: r);
    // dippr
    dippr_100 dippr_100_f32 (c: 5, t: r);
    dippr_101 dippr_101_f32 (c: 5, t: r);
    dippr_102 dippr_102_f32 (c: 4, t: r);
    dippr_104 dippr_104_f32 (c: 5, t: r);
    dippr_105 dippr_105_f32 (c: 4, t: r);
    dippr_106 dippr_106_f32 (c: 5, tc: r, t: r);
    dippr_107 dippr_107_f32 (c: 5, t: r);
    // groups
    group_sum group_sum_f32 (counts: s, values: s);
    // joback
    joback_tb joback_tb_f32 (sum: r);
    joback_tm joback_tm_f32 (sum: r);
    joback_tc joback_tc_f32 (tb: r, sum: r);
    joback_pc joback_pc_f32 (atoms: r, sum: r);
    joback_vc joback_vc_f32 (sum: r);
    joback_hf joback_hf_f32 (sum: r);
    joback_gf joback_gf_f32 (sum: r);
    joback_hvap joback_hvap_f32 (sum: r);
    joback_hfus joback_hfus_f32 (sum: r);
    joback_cp joback_cp_f32 (sums: 4, t: r);
    joback_viscosity joback_viscosity_f32 (mw: r, sums: 2, t: r);
    // lydersen
    lydersen_tc lydersen_tc_f32 (tb: r, sum: r);
    lydersen_pc lydersen_pc_f32 (mw: r, sum: r);
    lydersen_vc lydersen_vc_f32 (sum: r);
    // nasa
    nasa7_cp_r nasa7_cp_r_f32 (a: 7, t: r);
    nasa7_h_rt nasa7_h_rt_f32 (a: 7, t: r);
    nasa7_s_r nasa7_s_r_f32 (a: 7, t: r);
    nasa9_cp_r nasa9_cp_r_f32 (a: 9, t: r);
    nasa9_h_rt nasa9_h_rt_f32 (a: 9, t: r);
    nasa9_s_r nasa9_s_r_f32 (a: 9, t: r);
    shomate_cp shomate_cp_f32 (c: 8, t: r);
    shomate_enthalpy shomate_enthalpy_f32 (c: 8, t: r);
    shomate_entropy shomate_entropy_f32 (c: 8, t: r);
    // transport
    letsou_stiel_viscosity letsou_stiel_viscosity_f32 (tc: r, pc: r, omega: r, mw: r, t: r);
    chapman_enskog_viscosity chapman_enskog_viscosity_f32 (mw: r, sigma: r, eps_k: r, t: r);
    sato_riedel_conductivity sato_riedel_conductivity_f32 (tc: r, tb: r, mw: r, t: r);
    eucken_conductivity eucken_conductivity_f32 (mw: r, cv: r, eta: r);
    eucken_modified_conductivity eucken_modified_conductivity_f32 (mw: r, cv: r, eta: r);
    // vapor
    antoine_pressure antoine_pressure_f32 (a: r, b: r, c: r, t: r);
    antoine_temperature antoine_temperature_f32 (a: r, b: r, c: r, p: r);
    wagner_pressure wagner_pressure_f32 (coef: 4, tc: r, pc: r, t: r);
    wagner36_pressure wagner36_pressure_f32 (coef: 4, tc: r, pc: r, t: r);
    // vapor_cs
    lee_kesler_pressure lee_kesler_pressure_f32 (tc: r, pc: r, omega: r, t: r);
    ambrose_walton_pressure ambrose_walton_pressure_f32 (tc: r, pc: r, omega: r, t: r);
    acentric_factor acentric_factor_f32 (pc: r, psat: r);
    lee_kesler_acentric lee_kesler_acentric_f32 (tc: r, pc: r, tb: r);
    // vaporization
    watson_enthalpy watson_enthalpy_f32 (tc: r, t_ref: r, h_ref: r, n: r, t: r);
    pitzer_enthalpy pitzer_enthalpy_f32 (tc: r, omega: r, t: r);
    riedel_enthalpy riedel_enthalpy_f32 (tc: r, pc: r, tb: r);
    chen_enthalpy chen_enthalpy_f32 (tc: r, pc: r, tb: r);
}

/// The text of a `text` argument: `str(value)`, as in the ctypes layer.
fn text(value: &Bound<'_, PyAny>) -> PyResult<String> {
    Ok(value.str()?.to_str()?.to_owned())
}

/// Checks the syntax of an `InChIKey` (module `compound`).
#[pyfunction]
#[pyo3(signature = (key))]
fn is_inchikey(py: Python<'_>, key: &Bound<'_, PyAny>) -> PyResult<bool> {
    let key = text(key)?;
    run(py, &[("key", 1)], move || {
        Ok(ricemath_chem_props::is_inchikey(&key))
    })
}

/// Checks the syntax of an `InChIKey`; the same as `is_inchikey` (the f32 entry of the C API).
#[pyfunction]
#[pyo3(signature = (key))]
fn is_inchikey_f32(py: Python<'_>, key: &Bound<'_, PyAny>) -> PyResult<bool> {
    is_inchikey(py, key)
}

/// Numeric part of a parsed loader record; `present` is 0 for a blank or comment line. The
/// fields are those of the ctypes `Record`; bounds and coefficients stay f64.
#[pyclass(name = "Record", module = "pyrmathchemprops._native_pyo3")]
#[derive(Clone, Debug, Default)]
struct Record {
    /// 1 when a record was read, else 0.
    #[pyo3(get, set)]
    present: i32,
    /// Form code, 0 `antoine` to 11 `shomate`.
    #[pyo3(get, set)]
    form: i32,
    /// Number of coefficients used.
    #[pyo3(get, set)]
    count: u64,
    /// Lower bound in K.
    #[pyo3(get, set)]
    tmin: f64,
    /// Upper bound in K.
    #[pyo3(get, set)]
    tmax: f64,
    /// Coefficients in form order.
    #[pyo3(get, set)]
    coefficients: [f64; 8],
}

#[pymethods]
impl Record {
    /// A record with the given fields; a field that is not given is zero.
    #[new]
    #[pyo3(signature = (present = 0, form = 0, count = 0, tmin = 0.0, tmax = 0.0, coefficients = [0.0; 8]))]
    fn new(
        present: i32,
        form: i32,
        count: u64,
        tmin: f64,
        tmax: f64,
        coefficients: [f64; 8],
    ) -> Self {
        Self {
            present,
            form,
            count,
            tmin,
            tmax,
            coefficients,
        }
    }
}

/// The numeric record of a parsed core record, as `record_to_c` of the C library makes it.
fn record_of(parsed: Option<&CoreRecord<'_>>) -> Result<Record, Error> {
    let Some(r) = parsed else {
        return Ok(Record::default());
    };
    let unknown = || Error::InvalidInput {
        name: "",
        reason: "unknown error",
    };
    let form = FORMS
        .iter()
        .position(|f| *f == r.form)
        .and_then(|p| i32::try_from(p).ok())
        .ok_or_else(unknown)?;
    Ok(Record {
        present: 1,
        form,
        count: u64::try_from(r.count).map_err(|_| unknown())?,
        tmin: r.tmin,
        tmax: r.tmax,
        coefficients: r.coefficients,
    })
}

/// The core record of a numeric record, as `record_from_c` of the C library makes it.
fn core_record(r: &Record) -> Result<CoreRecord<'static>, Error> {
    let bad = |name: &'static str, reason: &'static str| Error::InvalidInput { name, reason };
    if r.present != 1 {
        return Err(bad("record", "must hold a parsed record"));
    }
    let form = usize::try_from(r.form)
        .ok()
        .and_then(|p| FORMS.get(p).copied())
        .ok_or_else(|| bad("form", "must be a form code"))?;
    Ok(CoreRecord {
        compound: Compound::new("record", None, None)?,
        property: "",
        form,
        tmin: r.tmin,
        tmax: r.tmax,
        coefficients: r.coefficients,
        count: usize::try_from(r.count).map_err(|_| bad("count", "must fit usize"))?,
    })
}

/// Parses one loader line (module `loader`); a blank or comment line gives `present` 0.
#[pyfunction]
#[pyo3(signature = (line))]
fn parse_record(py: Python<'_>, line: &Bound<'_, PyAny>) -> PyResult<Record> {
    let line = text(line)?;
    run(py, &[("line", 2)], move || {
        record_of(ricemath_chem_props::loader::parse_record(&line)?.as_ref())
    })
}

/// Parses one loader line; the same as `parse_record` (the record stays f64).
#[pyfunction]
#[pyo3(signature = (line))]
fn parse_record_f32(py: Python<'_>, line: &Bound<'_, PyAny>) -> PyResult<Record> {
    parse_record(py, line)
}

/// The `Record` of `record`; another type raises `TypeError`, as in the ctypes layer.
fn record_arg(record: &Bound<'_, PyAny>) -> PyResult<Record> {
    record
        .extract::<PyRef<'_, Record>>()
        .map(|r| r.clone())
        .map_err(|_| PyTypeError::new_err("record needs a Record"))
}

/// Evaluates a record at `t` in f64 (module `loader`).
#[pyfunction]
#[pyo3(signature = (record, t))]
fn record_eval(py: Python<'_>, record: &Bound<'_, PyAny>, t: &Bound<'_, PyAny>) -> PyResult<f64> {
    let record = record_arg(record)?;
    let t = f64::one(t)?;
    run(py, &[("record", 1), ("t", 1)], move || {
        ricemath_chem_props::loader::record_eval(&core_record(&record)?, t)
    })
}

/// Evaluates a record at `t` in f32 (module `loader`).
#[pyfunction]
#[pyo3(signature = (record, t))]
fn record_eval_f32(
    py: Python<'_>,
    record: &Bound<'_, PyAny>,
    t: &Bound<'_, PyAny>,
) -> PyResult<f32> {
    let record = record_arg(record)?;
    let t = f32::one(t)?;
    run(py, &[("record", 1), ("t", 1)], move || {
        ricemath_chem_props::loader::record_eval(&core_record(&record)?, t)
    })
}

/// Adds every public function of the ctypes package, the `Record` class and `__version__`.
pub(crate) fn add(module: &Bound<'_, PyModule>) -> PyResult<()> {
    add_numeric(module)?;
    module.add_function(wrap_pyfunction!(is_inchikey, module)?)?;
    module.add_function(wrap_pyfunction!(is_inchikey_f32, module)?)?;
    module.add_function(wrap_pyfunction!(parse_record, module)?)?;
    module.add_function(wrap_pyfunction!(parse_record_f32, module)?)?;
    module.add_function(wrap_pyfunction!(record_eval, module)?)?;
    module.add_function(wrap_pyfunction!(record_eval_f32, module)?)?;
    module.add_class::<Record>()?;
    module.add("__version__", ricemath_chem_props::VERSION)?;
    Ok(())
}
