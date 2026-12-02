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

func orderProperties[T Float](t *testing.T) {
	x := []T{4.5, -2, 7.25, 0.5, 3, 3}
	m, e := Median(slices.Clone(x))
	if e != nil {
		t.Fatal(e)
	}
	moved := mapSlice(x, func(v T) T { return T(4*v) + 10 })
	got, e := Median(slices.Clone(moved))
	momentClose(t, got, T(4*m)+10, e, 0, 0)
	reversed := slices.Clone(x)
	slices.Reverse(reversed)
	got, e = Median(reversed)
	momentClose(t, got, m, e, 0, 0)
	a, b := make([]T, 6), make([]T, 6)
	order := make([]int, 6)
	if e := Rank(x, TieMethodAverage, order, a); e != nil {
		t.Fatal(e)
	}
	if e := Rank(moved, TieMethodAverage, order, b); e != nil {
		t.Fatal(e)
	}
	var total T
	for _, v := range a {
		total += v
	}
	if !slices.Equal(a, b) || total != 21 {
		t.Fatal(a, b, total)
	}
}

func TestMedianRankShiftScaleAndPermutation(t *testing.T) {
	t.Run("f64", orderProperties[float64])
	t.Run("f32", orderProperties[float32])
}

func orderInvalid[T Float](t *testing.T) {
	x := []T{2, T(math.NaN()), 1}
	if e := SortValues(x); !isInvalid(e, "data") || x[0] != 2 || !isNaN(x[1]) || x[2] != 1 {
		t.Fatal(x, e)
	}
	if _, e := Median(x); !isInvalid(e, "data") || x[0] != 2 {
		t.Fatal(x, e)
	}
	if _, e := Median([]T{}); !isInvalid(e, "data") {
		t.Fatal(e)
	}
	for _, v := range []T{T(math.Inf(1)), T(math.Inf(-1))} {
		if e := SortValues([]T{1, v}); !isInvalid(e, "data") {
			t.Fatal(e)
		}
		if _, e := Median([]T{1, v}); !isInvalid(e, "data") {
			t.Fatal(e)
		}
	}
	if e := SortValues([]T{}); e != nil {
		t.Fatal(e)
	}
	got, e := Median([]T{7})
	momentClose(t, got, 7, e, 0, 0)
	got, e = Median([]T{maxOf[T](), maxOf[T]() * 0.5})
	momentClose(t, got, maxOf[T]()*0.75, e, 0, 0)
	z := []T{0, T(math.Copysign(0, -1))}
	if e := SortValues(z); e != nil || !math.Signbit(float64(z[0])) || math.Signbit(float64(z[1])) {
		t.Fatal(z, e)
	}
	for _, c := range []struct {
		x     []T
		order []int
		out   []T
		name  string
	}{
		{[]T{T(math.NaN())}, nil, nil, "data"}, {[]T{1, 2, 3}, make([]int, 2), nil, "order"}, {[]T{1, 2, 3}, make([]int, 3), make([]T, 2), "out"},
	} {
		if e := Rank(c.x, TieMethodMin, c.order, c.out); !isInvalid(e, c.name) {
			t.Fatal(e)
		}
	}
}

func TestSortValuesMedianRankErrorsNameTheArgumentAndNaNPolicy(t *testing.T) {
	t.Run("f64", orderInvalid[float64])
	t.Run("f32", orderInvalid[float32])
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
	z := []T{0, T(math.Copysign(0, -1))}
	out := make([]T, 2)
	if e := Rank(z, TieMethodAverage, make([]int, 2), out); e != nil || !slices.Equal(out, []T{1.5, 1.5}) {
		t.Fatal(out, e)
	}
}

func TestRankEveryMethod(t *testing.T) {
	t.Run("f64", rankMethods[float64])
	t.Run("f32", rankMethods[float32])
}
