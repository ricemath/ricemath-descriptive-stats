// Package stats calculates descriptive statistics for float32 and float64.
//
// It ports the Rust crate ricemath-descriptive-stats of this repository. The
// package is pure Go and uses the standard library only.
//
// It holds order statistics, quantiles, moments, robust location and scale,
// rank tests, Fisher exact tests and correlation coefficients. The package is
// unit-neutral: location and scale have the data unit. Moment ratios, ranks,
// correlations and p-values have no unit.
//
// # Types
//
// Generic functions accept the type set [Float]. Named types with the
// underlying type float32 or float64 also work. Tests return a [TestResult].
//
// # Errors
//
// Functions return a value and an error. The errors are [InvalidInputError]
// and [NoValueError]. Use errors.Is with [ErrInvalidInput] or [ErrNoValue] to
// classify an error. Use errors.As to read its fields.
//
// # Examples
//
// See the examples in example_test.go and the file README.md of this module.
package stats
