// Package stats ports the Rust crate ricemath-descriptive-stats in this repository:
// order statistics, quantiles, moments, robust location and scale, rank tests,
// Fisher exact tests, and correlation coefficients for float32 and float64.
// It is unit-neutral: location and scale have the data unit; moment ratios,
// ranks, correlations, and p-values have no unit.
package stats

// Version is the library version, matching the Rust crate.
const Version = "0.1.1"

// Float permits the two floating-point types and types with those underlying types.
type Float interface{ ~float32 | ~float64 }
