//! The error type of every function, and the shared input and result checks.
//!
//! Design point C3 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments, and computes nothing before they pass. The first
//! input that fails is the name in the error.

use core::fmt;

use crate::float::Float;
use crate::support::count_of;

/// Why a function gave no value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: a NaN or an infinite value in the data, too few values, a
    /// probability outside `[0, 1]`, a scratch slice that is too short, or an exact method
    /// that the data do not permit (for example ties).
    InvalidInput {
        /// The name of the argument (`"data"`, `"x"`, `"y"`, `"weights"`, `"p"`,
        /// `"proportion"`, `"method"`, `"table"`, `"scratch"`, `"order"`, `"out"`).
        name: &'static str,
        /// What is wrong.
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example the
    /// skewness of data with zero variance, a correlation with a constant input, or a result
    /// above the largest value of the type).
    NoValue {
        /// Why.
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// An [`Error::InvalidInput`] with the argument name and the reason.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// An [`Error::NoValue`] with the reason.
pub(crate) fn no_value(reason: &'static str) -> Error {
    Error::NoValue { reason }
}

/// Checks a data slice (design point C4): at least `min_len` values, each value finite (the
/// NaN policy: a NaN or an infinite value is an error, never a silent sort order), and a
/// length that the type counts exactly (below `2^24` for `f32`, `2^53` for `f64`).
/// Returns the length as a float.
pub(crate) fn check_data<T: Float>(
    name: &'static str,
    data: &[T],
    min_len: usize,
) -> Result<T, Error> {
    if data.len() < min_len {
        return Err(invalid(name, "has too few values"));
    }
    if !data.iter().all(|v| v.is_finite()) {
        return Err(invalid(
            name,
            "every value must be finite (no NaN, no infinity)",
        ));
    }
    count_of(data.len()).ok_or_else(|| invalid(name, "has too many values for this type"))
}

/// Checks that a caller buffer (`"scratch"`, `"order"`, `"out"`) holds at least `need`
/// elements.
pub(crate) fn check_len(name: &'static str, len: usize, need: usize) -> Result<(), Error> {
    if len >= need {
        Ok(())
    } else {
        Err(invalid(name, "is too short"))
    }
}

/// Checks a probability: finite, at least 0 and at most 1.
pub(crate) fn check_probability<T: Float>(name: &'static str, p: T) -> Result<(), Error> {
    if p.is_finite() && p >= T::ZERO && p <= T::ONE {
        Ok(())
    } else {
        Err(invalid(name, "must be finite, at least 0 and at most 1"))
    }
}

/// Checks a cut proportion of a trimmed or winsorized mean: finite, at least 0, below 1/2.
pub(crate) fn check_proportion<T: Float>(name: &'static str, p: T) -> Result<(), Error> {
    if p.is_finite() && p >= T::ZERO && p < T::HALF {
        Ok(())
    } else {
        Err(invalid(name, "must be finite, at least 0 and below 1/2"))
    }
}

/// Checks that `data` is sorted ascending. Call it after [`check_data`].
pub(crate) fn check_sorted<T: Float>(name: &'static str, data: &[T]) -> Result<(), Error> {
    if data.windows(2).all(|w| matches!(w, [a, b] if a <= b)) {
        Ok(())
    } else {
        Err(invalid(name, "must be sorted ascending"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (a result above the largest value
/// of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(no_value("the result is not a finite value of the type"))
    }
}

// The checks that only the function rows call are named here, so that the seed builds
// without a dead-code exception before those rows exist. Keep this list.
const _: fn(&'static str, f64) -> Result<(), Error> = check_probability;
const _: fn(&'static str, f64) -> Result<(), Error> = check_proportion;
const _: fn(&'static str, &[f64]) -> Result<(), Error> = check_sorted;
const _: fn(f64) -> Result<f64, Error> = value;

#[cfg(test)]
mod tests {
    use super::{
        Error, check_data, check_len, check_probability, check_proportion, check_sorted, no_value,
        value,
    };

    #[test]
    fn data_checks() {
        assert_eq!(check_data("data", &[1.0_f64, 2.0, 3.0], 3), Ok(3.0));
        assert!(matches!(
            check_data("x", &[1.0_f64], 2),
            Err(Error::InvalidInput { name: "x", .. })
        ));
        assert!(check_data("data", &[1.0_f32, f32::NAN], 1).is_err());
        assert!(check_data("data", &[f64::INFINITY], 1).is_err());
        assert!(check_data::<f64>("data", &[], 1).is_err());
        assert_eq!(check_sorted("data", &[1.0_f64, 1.0, 3.0]), Ok(()));
        assert!(matches!(
            check_sorted("data", &[1.0_f64, 3.0, 2.0]),
            Err(Error::InvalidInput { name: "data", .. })
        ));
        assert_eq!(check_len("scratch", 4, 4), Ok(()));
        assert!(check_len("scratch", 3, 4).is_err());
    }

    #[test]
    fn scalar_checks() {
        assert_eq!(check_probability("p", 0.0_f64), Ok(()));
        assert_eq!(check_probability("p", 1.0_f32), Ok(()));
        for bad in [-0.1_f64, 1.5, f64::NAN, f64::INFINITY] {
            assert!(check_probability("p", bad).is_err());
        }
        assert_eq!(check_proportion("proportion", 0.0_f64), Ok(()));
        assert_eq!(check_proportion("proportion", 0.499_f32), Ok(()));
        for bad in [0.5_f64, -0.0001, f64::NAN] {
            assert!(check_proportion("proportion", bad).is_err());
        }
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(matches!(no_value("r"), Error::NoValue { reason: "r" }));
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        let e = Error::InvalidInput {
            name: "data",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input data: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
