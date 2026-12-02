package stats

import (
	"math"
	"testing"
)

func mwReplay[T Float](t *testing.T, errs int) {
	replayAll(t, "mann_whitney", func(x, y []T, a [5]T) (out[T], error) {
		r, e := MannWhitney(x, y, alternative(t, a[0]), method(t, a[1]), flag(t, a[2]), make([]T, len(x)+len(y)+len(x)*len(y)/2+1))
		return tst(r), e
	}, 148-errs, errs)
}

func TestMannWhitneyReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { mwReplay[float64](t, 26) })
	t.Run("f32", func(t *testing.T) { mwReplay[float32](t, 32) })
}

func mwGet(t *testing.T, x, y []float64, a Alternative, m Method, c bool) TestResult[float64] {
	t.Helper()
	r, e := MannWhitney(x, y, a, m, c, make([]float64, max(len(x)+len(y), len(x)*len(y)/2+1)))
	if e != nil {
		t.Fatal(e)
	}
	return r
}

func TestMannWhitneySymmetryAndShift(t *testing.T) {
	x, y := []float64{1.5, 3, 4.25, 8}, []float64{2, 5.5, 6}
	sx, sy := mapSlice(x, func(v float64) float64 { return v + 100 }), mapSlice(y, func(v float64) float64 { return v + 100 })
	for _, m := range []Method{MethodExact, MethodAsymptotic} {
		for _, c := range []bool{false, true} {
			for _, a := range []Alternative{AlternativeLess, AlternativeGreater, AlternativeTwoSided} {
				if mwGet(t, x, y, a, m, c) != mwGet(t, sx, sy, a, m, c) {
					t.Fatal("shift")
				}
			}
			l, g := mwGet(t, x, y, AlternativeLess, m, c), mwGet(t, y, x, AlternativeGreater, m, c)
			if l.Statistic+g.Statistic != 12 {
				t.Fatal("U symmetry")
			}
			fisherClose(t, l.PValue, g.PValue)
		}
	}
}

func TestMannWhitneyExactDistributionIsAProbability(t *testing.T) {
	if mwGet(t, []float64{1}, []float64{2, 3}, AlternativeLess, MethodExact, false).PValue != 1.0/3 {
		t.Fatal("singleton")
	}
	var frequencies [13]int
	var cdf [13]float64
	for a := 1; a <= 5; a++ {
		for b := a + 1; b <= 6; b++ {
			for c := b + 1; c <= 7; c++ {
				x := []float64{float64(a), float64(b), float64(c)}
				var y []float64
				for v := 1; v <= 7; v++ {
					if v != a && v != b && v != c {
						y = append(y, float64(v))
					}
				}
				r := mwGet(t, x, y, AlternativeLess, MethodExact, false)
				u := a + b + c - 6
				if r.Statistic != float64(u) {
					t.Fatal(r)
				}
				frequencies[u]++
				cdf[u] = r.PValue
			}
		}
	}
	total, previous := 0, 0.0
	for i, f := range frequencies {
		total += f
		if cdf[i] < previous || math.Abs(cdf[i]-previous-float64(f)/35) > 1e-15 {
			t.Fatal("null mass", i)
		}
		previous = cdf[i]
	}
	if total != 35 || previous != 1 {
		t.Fatal(total, previous)
	}
}

func TestMannWhitneyInvalidAndDegenerateInputs(t *testing.T) {
	for _, c := range []struct {
		x, y []float64
		m    Method
		room int
		want string
	}{
		{[]float64{1, 2}, []float64{2, 3}, MethodExact, 16, "InvalidInput:method"},
		{nil, []float64{2}, MethodExact, 16, "InvalidInput:x"},
		{[]float64{1}, nil, MethodExact, 16, "InvalidInput:y"},
		{[]float64{math.NaN()}, nil, MethodExact, 0, "InvalidInput:x"},
		{[]float64{1}, []float64{math.Inf(1)}, MethodExact, 0, "InvalidInput:y"},
		{[]float64{1}, []float64{1}, MethodAsymptotic, 16, "NoValue"},
		{[]float64{1}, []float64{1}, MethodExact, 0, "InvalidInput:scratch"},
	} {
		_, e := MannWhitney(c.x, c.y, AlternativeLess, c.m, false, make([]float64, c.room))
		if !errorOK(c.want, e) {
			t.Fatal(c, e)
		}
	}
}
