//! The pyo3 module `pyrmathchemprops._native_pyo3` and its exception classes.
//!
//! The exception classes have the names, base classes, fields and status numbers of
//! `python/pyrmathchemprops/_errors.py`, the classes of the ctypes layer. A core
//! [`ricemath_chem_props::Error`] becomes the status number that the C library returns for it,
//! and the status number selects the class, as in the ctypes layer: the low byte is the kind
//! (1 invalid input, 2 no value, 3 null pointer, 4 panic, any other kind unknown).

use core::panic::AssertUnwindSafe;

mod functions;
mod keep;

use pyo3::prelude::*;
use ricemath_chem_props::Error;

/// Status of a caught internal panic (kind 4).
const PANIC: i32 = 4;
/// The reason of a caught internal panic.
const PANIC_REASON: &str = "the library had an internal error";
/// The name of the Python module that holds the exception classes.
const ERRORS_MODULE: &core::ffi::CStr = c"pyrmathchemprops._pyo3_errors";

/// The Python source of the exception classes (a mirror of `_errors.py` without ctypes).
const ERRORS_SOURCE: &core::ffi::CStr = cr#"
"""Exception classes of pyrmathchemprops._native_pyo3: mirrors of pyrmathchemprops._errors."""

_POSITION_MIN = 256
_KIND_NAMES = {0: "ok", 1: "invalid_input", 2: "no_value", 3: "null_pointer", 4: "panic", 5: "unknown_error"}
_FIELDS = ("expected", "found", "index", "expected_value", "found_value")


class ChemPropsError(Exception):
    """Base class: a call failed with a nonzero status."""

    def __init__(self, status, name="", reason="", **fields):
        """Keep the status and the detail; a number field that is not given is None."""
        self.status = status
        self.kind = status & 255
        self.kind_name = _KIND_NAMES.get(self.kind, "unknown")
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= _POSITION_MIN else None
        for attr in _FIELDS:
            setattr(self, attr, fields.get(attr))
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(ChemPropsError, ValueError):
    """Kind 1: the core rejected an input."""


class NoValueError(ChemPropsError, ArithmeticError):
    """Kind 2: the core has no value (a numeric failure)."""


class NullPointerError(ChemPropsError):
    """Kind 3: a required pointer was null."""


class PanicError(ChemPropsError):
    """Kind 4: an internal panic was caught."""


class UnknownError(ChemPropsError):
    """Kind 5, or a kind that this package does not know."""


CLASSES = {1: InvalidInputError, 2: NoValueError, 3: NullPointerError, 4: PanicError}
ERROR_CLASSES = (ChemPropsError, *CLASSES.values(), UnknownError)
for _cls in ERROR_CLASSES:
    _cls.__module__ = "pyrmathchemprops._native_pyo3"


def error_class(status):
    """Return the class of the kind of `status` (the low byte)."""
    return CLASSES.get(status & 255, UnknownError)
"#;

/// Returns the C status number (the one the C library returns), argument name and reason of a
/// core error; a variant that this module does not know is kind 5.
fn status_of(error: &Error) -> (i32, &'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } => (1, name, reason),
        Error::NoValue { reason } => (2, "", reason),
        _ => (
            5,
            "",
            "the core returned an error that this module does not know",
        ),
    }
}

/// Makes the Python exception of `status`, with the class that the ctypes layer raises.
fn status_error(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyErr {
    let made = py
        .import(ERRORS_MODULE.to_str().unwrap_or_default())
        .and_then(|module| module.getattr("error_class"))
        .and_then(|select| select.call1((status,)))
        .and_then(|class| class.call1((status, name, reason)));
    match made {
        Ok(value) => PyErr::from_value(value),
        Err(error) => error,
    }
}

/// Runs `call`; a core error becomes its exception class and a panic becomes `PanicError`.
fn guard<T>(py: Python<'_>, call: impl FnOnce() -> Result<T, Error>) -> PyResult<T> {
    match std::panic::catch_unwind(AssertUnwindSafe(call)) {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(error)) => {
            let (status, name, reason) = status_of(&error);
            Err(status_error(py, status, name, reason))
        }
        Err(_) => Err(status_error(py, PANIC, "", PANIC_REASON)),
    }
}

/// Raises the exception class of `status` with `name` and `reason` (a test hook).
#[pyfunction]
#[pyo3(name = "raise_status", signature = (status, name = "", reason = ""))]
fn raise_status(py: Python<'_>, status: i32, name: &str, reason: &str) -> PyResult<()> {
    Err(status_error(py, status, name, reason))
}

/// Raises the exception of a core error: `"invalid_input"`, `"no_value"`, else a panic (a test
/// hook for the Rust error mapping).
#[pyfunction]
#[pyo3(name = "raise_core_error")]
fn raise_core_error(py: Python<'_>, which: &str) -> PyResult<()> {
    let error = match which {
        "invalid_input" => Error::InvalidInput {
            name: "t",
            reason: "must be finite",
        },
        "no_value" => Error::NoValue {
            reason: "the result is not finite",
        },
        _ => return guard(py, || std::panic::resume_unwind(Box::new(()))),
    };
    guard(py, || Err(error))
}

/// The module `pyrmathchemprops._native_pyo3`: every public name of the exception module, every
/// public function of the ctypes package, and the test hooks.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let errors = PyModule::from_code(py, ERRORS_SOURCE, c"_pyo3_errors.py", ERRORS_MODULE)?;
    for (name, value) in errors.dict() {
        if !name.extract::<String>()?.starts_with('_') {
            module.add(name.extract::<String>()?, value)?;
        }
    }
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    functions::add(module)?;
    Ok(())
}
