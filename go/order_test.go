package stats

import (
	"math"
	"slices"
	"testing"
)

func replayOrder[T Float](t *testing.T) {
	t.Helper()
	n, errs, medErr := 112, 2, 3
	if is32[T]() {
		n, errs, medErr = 108, 3, 5
	}
	replayAll(t, "sort_values", func(x, _ []T, _ [5]T) (out[T], error) {
		v := slices.Clone(x)
		e := SortValues(v)
		return out[T]{kind: 1, vs: v}, e
	}, n, errs)
	replayAll(t, "median", func(x, _ []T, _ [5]T) (out[T], error) { v, e := Median(slices.Clone(x)); return val(v), e }, 15, medErr)
	replayAll(t, "rank", func(x, _ []T, a [5]T) (out[T], error) {
		v := make([]T, len(x))
		e := Rank(x, tie(t, a[0]), make([]int, len(x)), v)
		return out[T]{kind: 1, vs: v}, e
	}, 265, 15)
}

func TestSortValuesMedianRankReplay(t *testing.T) {
	t.Run("f64", replayOrder[float64])
	t.Run("f32", replayOrder[float32])
}

func rankMethods[T Float](t *testing.T) {
	x := []T{3, 1, 3, 2, 3}
	for _, c := range []struct {
		method TieMethod
		want   []T
	}{
		{TieMethodAverage, []T{4, 1, 4, 2, 4}}, {TieMethodMin, []T{3, 1, 3, 2, 3}}, {TieMethodMax, []T{5, 1, 5, 2, 5}}, {TieMethodDense, []T{3, 1, 3, 2, 3}}, {TieMethodOrdinal, []T{3, 1, 4, 2, 5}},
	} {
		order, out := make([]int, 6), make([]T, 6)
		order[5], out[5] = 99, 99
		if e := Rank(x, c.method, order, out); e != nil || !slices.Equal(out[:5], c.want) || !slices.Equal(order[:5], []int{1, 3, 0, 2, 4}) || order[5] != 99 || out[5] != 99 {
			t.Fatal(c.method, order, out, e)
		}
	}
}

func TestRankEveryMethod(t *testing.T) {
	t.Run("f64", rankMethods[float64])
	t.Run("f32", rankMethods[float32])
}

// Given finite data, a positive affine transform preserves ranks and moves the median.
func orderProperties[T Float](t *testing.T) {
	t.Helper()
	x := []T{4.5, -2, 7.25, 0.5, 3, 3}
	before := slices.Clone(x)
	moved := make([]T, len(x))
	for i, v := range x {
		moved[i] = 10 + T(4*v)
	}
	m, e := Median(slices.Clone(x))
	if e != nil {
		t.Fatal(e)
	}
	v, e := Median(slices.Clone(moved))
	momentClose(t, v, e, 10+T(4*m), 0)
	reversed := slices.Clone(x)
	slices.Reverse(reversed)
	v, e = Median(reversed)
	momentClose(t, v, e, m, 0)
	order, a, b := make([]int, len(x)), make([]T, len(x)), make([]T, len(x))
	if e := Rank(x, TieMethodAverage, order, a); e != nil {
		t.Fatal(e)
	}
	if e := Rank(moved, TieMethodAverage, order, b); e != nil {
		t.Fatal(e)
	}
	var total T
	for _, r := range a {
		total += r
	}
	if !slices.Equal(a, b) || total != 21 || !slices.Equal(x, before) {
		t.Fatal("rank identity or input preservation", a, b, x)
	}
}

func TestMedianRankShiftScaleAndPermutation(t *testing.T) {
	t.Run("f64", orderProperties[float64])
	t.Run("f32", orderProperties[float32])
}

// Given nonfinite data or short storage, validation precedes every mutation.
func orderErrors[T Float](t *testing.T) {
	t.Helper()
	for _, bad := range []T{T(math.NaN()), T(math.Inf(1)), T(math.Inf(-1))} {
		for _, f := range []func([]T) error{SortValues[T], func(x []T) error { _, e := Median(x); return e }} {
			x := []T{2, bad, 1}
			if e := f(x); !errorOK("InvalidInput:data", e) || x[0] != 2 || x[2] != 1 || totalCmp(x[1], bad) != 0 {
				t.Fatal("invalid data mutated", x, e)
			}
		}
	}
	_, e := Median[T](nil)
	if !errorOK("InvalidInput:data", e) {
		t.Fatal(e)
	}
	if e := SortValues[T](nil); e != nil {
		t.Fatal(e)
	}
	for _, c := range []struct {
		x    []T
		n, m int
		name string
	}{
		{nil, 0, 0, "data"},
		{[]T{T(math.NaN())}, 0, 0, "data"},
		{[]T{1, 2, 3}, 2, 2, "order"},
		{[]T{1, 2, 3}, 3, 2, "out"},
	} {
		order, out := make([]int, c.n), make([]T, c.m)
		for i := range order {
			order[i] = 99
		}
		for i := range out {
			out[i] = 99
		}
		e := Rank(c.x, TieMethodMin, order, out)
		if !errorOK("InvalidInput:"+c.name, e) || slices.ContainsFunc(order, func(v int) bool { return v != 99 }) || slices.ContainsFunc(out, func(v T) bool { return v != 99 }) {
			t.Fatal("error name or mutated storage", c, order, out, e)
		}
	}
}

func TestSortValuesMedianRankErrorsNameTheArgument(t *testing.T) {
	t.Run("f64", orderErrors[float64])
	t.Run("f32", orderErrors[float32])
}

func orderZerosAndMedian[T Float](t *testing.T) {
	t.Helper()
	x := []T{0, T(math.Copysign(0, -1))}
	if e := SortValues(x); e != nil || !math.Signbit(float64(x[0])) || math.Signbit(float64(x[1])) {
		t.Fatal("total order", x, e)
	}
	out := make([]T, 2)
	if e := Rank(x, TieMethodAverage, make([]int, 2), out); e != nil || !slices.Equal(out, []T{1.5, 1.5}) {
		t.Fatal("signed zeros must tie", out, e)
	}
	m, e := Median([]T{7})
	momentClose(t, m, e, T(7), 0)
	m, e = Median([]T{maxOf[T](), maxOf[T]() * 0.5})
	momentClose(t, m, e, maxOf[T]()*0.75, 0)
}

func TestSortValuesMedianFollowNaNPolicy(t *testing.T) {
	t.Run("f64", orderZerosAndMedian[float64])
	t.Run("f32", orderZerosAndMedian[float32])
}
