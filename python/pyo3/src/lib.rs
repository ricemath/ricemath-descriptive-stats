//! The native module `pyrmathstats._native_pyo3`: the exception classes of `pyrmathstats._errors`
//! (names, bases, fields and status numbers), and the map from a core [`Error`] to the class that
//! the ctypes layer raises for the same C status; every public function of the ctypes package
//! (module `functions`). The two functions with a leading underscore are private test hooks.

mod functions;
mod keep;

use pyo3::prelude::*;
use pyo3::types::{PyDict, PyTuple};
use ricemath_descriptive_stats::Error;

/// The C status of an invalid input (`RM_STATS_INVALID_INPUT`).
const INVALID_INPUT: i32 = 1;
/// The C status of an input with no value (`RM_STATS_NO_VALUE`).
const NO_VALUE: i32 = 2;
/// The C status of an unknown error (`RM_STATS_UNKNOWN_ERROR`).
const UNKNOWN_ERROR: i32 = 5;

/// Each subclass of `StatsError`: its name, its builtin second base, and its C status (the
/// order of the class list in `_errors.check`).
const CLASSES: [(&str, &str, i32); 5] = [
    ("InvalidInputError", "ValueError", 1),
    ("NoValueError", "ArithmeticError", 2),
    ("NullPointerError", "ValueError", 3),
    ("PanicError", "ArithmeticError", 4),
    ("UnknownError", "ArithmeticError", 5),
];

/// The kind number of a status, as `rm_stats_error_kind` gives it.
fn kind(status: i32) -> i32 {
    status & 255
}

/// The kind name of a status, as `rm_stats_error_kind_name` gives it.
fn kind_name(status: i32) -> &'static str {
    match kind(status) {
        0 => "ok",
        1 => "invalid_input",
        2 => "no_value",
        3 => "null_pointer",
        4 => "panic",
        5 => "unknown_error",
        _ => "unknown",
    }
}

/// The name of the class that `_errors.check` raises for a nonzero status.
fn class_name(status: i32) -> &'static str {
    let k = kind(status);
    CLASSES
        .iter()
        .find(|(_, _, s)| *s == k)
        .map_or("UnknownError", |(name, _, _)| name)
}

/// The C status and the field and reason texts of a core error, as the C library maps it.
fn status_of(error: &Error) -> (i32, &'static str, &'static str) {
    match error {
        Error::InvalidInput { name, reason } => (INVALID_INPUT, name, reason),
        Error::NoValue { reason } => (NO_VALUE, "", reason),
        _ => (UNKNOWN_ERROR, "", "unknown core error"),
    }
}

/// Makes the exception of a nonzero status with the fields of `StatsError.__init__`.
fn error_for(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<PyErr> {
    let class = module.getattr(class_name(status))?;
    let message = format!("{}: {name}: {reason}", kind_name(status));
    let error = class.call1((message,))?;
    error.setattr("status", status)?;
    error.setattr("kind", kind(status))?;
    error.setattr("kind_name", kind_name(status))?;
    error.setattr("name", name)?;
    error.setattr("reason", reason)?;
    let position = (status >= 256).then_some((status >> 8) - 1);
    error.setattr("position", position)?;
    Ok(PyErr::from_value(error))
}

/// The C status of a kind and the zero-based C parameter position, as the C library encodes it.
fn positioned(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .and_then(|p| p.checked_add(1))
        .and_then(|p| p.checked_mul(256))
        .and_then(|p| p.checked_add(kind))
        .unwrap_or(kind)
}

/// The exception of a core error raised by the C function of the parameter names `params`
/// (the C names in order, with `sorted` also standing for `data`).
fn raise(module: &Bound<'_, PyModule>, error: &Error, params: &[&str]) -> PyErr {
    let (status, name, reason) = status_of(error);
    let status = if status == INVALID_INPUT {
        let at = params
            .iter()
            .position(|p| *p == name || (*p == "sorted" && name == "data"));
        positioned(status, at)
    } else {
        status
    };
    error_for(module, status, name, reason).unwrap_or_else(|e| e)
}

/// The exception of a core error.
fn core_error(module: &Bound<'_, PyModule>, error: &Error) -> PyErr {
    let (status, name, reason) = status_of(error);
    error_for(module, status, name, reason).unwrap_or_else(|e| e)
}

/// Test hook: raises the exception of a C status, as `_errors.check` does; returns for 0.
#[pyfunction]
#[pyo3(pass_module, name = "_raise_status")]
fn raise_status(
    module: &Bound<'_, PyModule>,
    status: i32,
    name: &str,
    reason: &str,
) -> PyResult<()> {
    if status == 0 {
        return Ok(());
    }
    Err(error_for(module, status, name, reason)?)
}

/// Test hook: raises the exception of the core error of a kind name (`"invalid_input"` or
/// `"no_value"`).
#[pyfunction]
#[pyo3(pass_module, name = "_raise_core_error")]
fn raise_core_error(module: &Bound<'_, PyModule>, kind: &str) -> PyResult<()> {
    let error = match kind {
        "invalid_input" => Error::InvalidInput {
            name: "data",
            reason: "has too few values",
        },
        "no_value" => Error::NoValue {
            reason: "the result is not a finite value of the type",
        },
        _ => {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "kind must be invalid_input or no_value",
            ));
        }
    };
    Err(core_error(module, &error))
}

/// Makes a class with `type(name, bases, namespace)` in this module.
fn make_class<'py>(
    module: &Bound<'py, PyModule>,
    name: &str,
    bases: &Bound<'py, PyTuple>,
    doc: &str,
) -> PyResult<Bound<'py, PyAny>> {
    let py = module.py();
    let namespace = PyDict::new(py);
    namespace.set_item("__module__", "pyrmathstats._native_pyo3")?;
    namespace.set_item("__doc__", doc)?;
    let class = py
        .import("builtins")?
        .getattr("type")?
        .call1((name, bases, namespace))?;
    module.add(name, &class)?;
    Ok(class)
}

/// The module `pyrmathstats._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(module: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = module.py();
    let builtins = py.import("builtins")?;
    let base = PyTuple::new(py, [builtins.getattr("Exception")?])?;
    let stats_error = make_class(
        module,
        "StatsError",
        &base,
        "A C failure with its encoded status and available detail fields.",
    )?;
    for (name, second, _) in CLASSES {
        let bases = PyTuple::new(py, [stats_error.clone(), builtins.getattr(second)?])?;
        make_class(module, name, &bases, "")?;
    }
    module.add("__version__", ricemath_descriptive_stats::VERSION)?;
    functions::add_types(module)?;
    functions::add(module)?;
    module.add_function(wrap_pyfunction!(raise_status, module)?)?;
    module.add_function(wrap_pyfunction!(raise_core_error, module)?)?;
    Ok(())
}
