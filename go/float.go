package stats

import (
	"cmp"
	"math"
)

// abs, floor and conversions are exact or correctly rounded for both widths.
// sqrt and mul_add are correctly rounded in float64; narrowing to float32 may
// round twice. exp, ln, lnGamma and erfc use Go algorithms rather than Rust libm;
// float32 evaluates in float64 then narrows. Agreement is within fixture bounds,
// not a promise of identical libm bits for these transcendental operations.
func is32[T Float]() bool { return T(1+0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func toF64[T Float](v T) float64   { return float64(v) }
func fmin[T Float](x, y T) T {
	if x < y {
		return x
	}
	return y
}

func fmax[T Float](x, y T) T {
	if x > y {
		return x
	}
	return y
}
func isFinite[T Float](x T) bool { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool    { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T         { return T(math.Abs(float64(x))) }
func floor[T Float](x T) T       { return T(math.Floor(float64(x))) }

//nolint:revive // Match the Rust Float trait operation named by the port specification.
func mul_add[T Float](x, a, b T) T { return T(math.FMA(float64(x), float64(a), float64(b))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func erfc[T Float](x T) T          { return T(math.Erfc(float64(x))) }
func lnGamma[T Float](x T) T {
	v, _ := math.Lgamma(float64(x))
	return T(v)
}

// Transform the original bits to unsigned sortable keys, preserving NaN payloads.
func totalCmp[T Float](x, y T) int {
	key := func(v T) uint64 {
		bits := math.Float64bits(float64(v))
		if is32[T]() {
			bits = uint64(math.Float32bits(float32(v))) << 32
		}
		if bits&(uint64(1)<<63) != 0 {
			return ^bits
		}
		return bits | (uint64(1) << 63)
	}
	return cmp.Compare(key(x), key(y))
}

func checkData[T Float](name string, data []T, minLen int) (T, error) {
	if len(data) < minLen {
		return 0, &InvalidInputError{Name: name, Reason: "has too few values"}
	}
	for _, v := range data {
		if !isFinite(v) {
			return 0, &InvalidInputError{Name: name, Reason: "every value must be finite (no NaN, no infinity)"}
		}
	}
	limit := uint64(1) << 53
	if is32[T]() {
		limit = uint64(1) << 24
	}
	if uint64(len(data)) >= limit {
		return 0, &InvalidInputError{Name: name, Reason: "has too many values for this type"}
	}
	return T(len(data)), nil
}

func checkLen(name string, length, need int) error {
	if length >= need {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "is too short"}
}

func checkProbability[T Float](name string, p T) error {
	if isFinite(p) && p >= 0 && p <= 1 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite, at least 0 and at most 1"}
}

func checkProportion[T Float](name string, p T) error {
	if isFinite(p) && p >= 0 && p < 0.5 {
		return nil
	}
	return &InvalidInputError{Name: name, Reason: "must be finite, at least 0 and below 1/2"}
}

func checkSorted[T Float](name string, data []T) error {
	for i := 1; i < len(data); i++ {
		if data[i-1] <= data[i] {
			continue
		}
		return &InvalidInputError{Name: name, Reason: "must be sorted ascending"}
	}
	return nil
}
