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
