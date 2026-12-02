package stats

import (
	"math"
	"sort"
)

// maxOf returns the largest finite value of T.
func maxOf[T Float]() T {
	if is32[T]() {
		return fromF64[T](math.MaxFloat32)
	}
	return fromF64[T](math.MaxFloat64)
}

// countOf returns n as T when T holds it exactly (n < 2^24 for float32, 2^53 for float64).
func countOf[T Float](n uint64) (T, bool) {
	limit := uint64(1) << 53
	if is32[T]() {
		limit = uint64(1) << 24
	}
	if n >= limit {
		return 0, false
	}
	return T(n), true
}

// sum is a compensated (Neumaier) sum; every sum over data goes through it.
type sum[T Float] struct{ s, c T }

func (a *sum[T]) add(x T) {
	t := a.s + x
	if abs(a.s) >= abs(x) {
		a.c += (a.s - t) + x
	} else {
		a.c += (x - t) + a.s
	}
	a.s = t
}

func (a *sum[T]) value() T { return a.s + a.c }

// floorProduct returns j = floor(a*b) and the exact fraction hi + lo of a*b - j.
func floorProduct[T Float](a, b T) (j, hi, lo T) {
	h := T(a * b)
	lo = mulAdd(a, b, -h)
	f := floor(h)
	switch {
	case h > f:
		return f, h - f, lo
	case lo < 0:
		return f - 1, 1, lo
	}
	return f, 0, lo
}

// midpoint returns (a+b)/2 with one rounding unless a+b could overflow.
func midpoint[T Float](a, b T) T {
	half := T(maxOf[T]() * 0.5)
	if abs(a) <= half && abs(b) <= half {
		return (a + b) * 0.5
	}
	return T(a*0.5) + T(b*0.5)
}

// sortedRank returns the average rank (from 1) of v in the ascending slice;
// NaN when a count is not exact in T.
func sortedRank[T Float](sorted []T, v T) T {
	below := sort.Search(len(sorted), func(i int) bool { return sorted[i] >= v })
	upto := sort.Search(len(sorted), func(i int) bool { return sorted[i] > v })
	b, okB := countOf[T](uint64(below))
	u, okU := countOf[T](uint64(upto))
	if !okB || !okU {
		return T(math.NaN())
	}
	return (b + u + 1) * 0.5
}

// tieSum returns the sum of t^3 - t over the groups of equal values of an ascending slice.
func tieSum[T Float](sorted []T) T {
	var total sum[T]
	var t T
	for i, v := range sorted {
		if i > 0 && sorted[i-1] >= v {
			t++
		} else {
			total.add(T(t*t*t) - t)
			t = 1
		}
	}
	total.add(T(t*t*t) - t)
	return total.value()
}

// normalSF returns the upper normal tail P(Z > z) = erfc(z/sqrt 2)/2.
func normalSF[T Float](z T) T {
	return T(0.5) * erfc(T(z*fromF64[T](float64(math.Sqrt2/2))))
}

func noValue(reason string) error { return &NoValueError{Reason: reason} }

func invalid(name, reason string) error { return &InvalidInputError{Name: name, Reason: reason} }

// finiteValue returns v, or NoValue when v is not finite.
func finiteValue[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, noValue("the result is not a finite value of the type")
}
