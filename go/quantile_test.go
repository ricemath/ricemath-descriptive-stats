package stats

import (
	"math"
	"testing"
)

func replayQuantile[T Float](t *testing.T) {
	t.Helper()
	q := func(x, _ []T, a [5]T) (out[T], error) {
		v, e := Quantile(append([]T(nil), x...), a[0], quantileType(t, a[1]))
		return val(v), e
	}
	qs := func(x, _ []T, a [5]T) (out[T], error) {
		v, e := QuantileSorted(x, a[0], quantileType(t, a[1]))
		return val(v), e
	}
	iq := func(x, _ []T, a [5]T) (out[T], error) {
		v, e := Iqr(append([]T(nil), x...), quantileType(t, a[0]))
		return val(v), e
	}
	qe := 7
	if is32[T]() {
		qe = 124
	}
	replayAll(t, "quantile", q, 1060, qe)
	replayAll(t, "quantile_sorted", qs, 593, 8)
	replayAll(t, "iqr", iq, 84, 12)
}

func TestQuantileReplay(t *testing.T) {
	t.Run("f64", replayQuantile[float64])
	t.Run("f32", replayQuantile[float32])
}

func cp3[T Float](s []T) []T { return append([]T(nil), s...) }

// Given every type, quantiles are monotone in p and the ends are min and max.
func TestQuantileMonotoneAndSortedForm(t *testing.T) {
	data := []float64{3, 1, 4, 1, 5, 9, 2, 6}
	sorted := cp3(data)
	_ = SortValues(sorted)
	for k := uint32(1); k <= 9; k++ {
		kind, _ := QuantileTypeFromNumber(k)
		prev := math.Inf(-1)
		for i := 0; i <= 20; i++ {
			p := float64(i) / 20
			v, e1 := Quantile(cp3(data), p, kind)
			s, e2 := QuantileSorted(sorted, p, kind)
			if v < prev || e1 != nil || e2 != nil || s != v || (i == 0 && v != 1) || (i == 20 && v != 9) {
				t.Errorf("%v p=%v: %v %v", kind, p, v, s)
			}
			prev = v
		}
	}
	_, err := QuantileSorted(data, 0.5, QuantileTypeType7)
	wantInvalid(t, err, "data")
	_, err = Iqr(cp3(data), QuantileTypeType7)
	if err != nil {
		t.Error(err)
	}
}

func wqReplay[T Float](t *testing.T, file string) {
	t.Helper()
	var counts, errs, external [3]int
	for _, c := range dataRows(t, file) {
		if len(c) != 9 {
			t.Fatalf("row shape: %v", c)
		}
		for _, j := range []int{1, 2} {
			if c[j] == "-" {
				c[j] = ""
			}
		}
		x, w, p := parseList[T](c[1]), parseList[T](c[2]), fromF64[T](num(c[3]))
		ox, ow := cp3(x), cp3(w)
		var got T
		var err error
		i := map[string]int{"weighted_quantile": 0, "weighted_quantile_sorted": 1, "weighted_median": 2}[c[0]]
		switch c[0] {
		case "weighted_quantile":
			got, err = WeightedQuantile(x, w, p)
		case "weighted_quantile_sorted":
			got, err = WeightedQuantileSorted(x, w, p)
		case "weighted_median":
			got, err = WeightedMedian(x, w)
		default:
			t.Fatalf("function %s", c[0])
		}
		counts[i]++
		if c[4] != "-" {
			errs[i]++
			if !errorOK(c[4], err) {
				t.Errorf("%v: %v", c, err)
			}
			if !sameBits(ox, x) || !sameBits(ow, w) {
				t.Errorf("invalid inputs changed: %v", c)
			}
			continue
		}
		oracle, scale := num(c[5]), num(c[6])
		if err != nil || !within(abs(float64(got)-oracle), num(c[7])*float64(epsilon[T]())*scale) {
			t.Errorf("%v: %v %v", c, got, err)
		}
		if c[8] != "-" {
			external[i]++
			if !within(abs(float64(got)-num(c[8])), 1e-6*scale) {
				t.Errorf("external: %v", c)
			}
		}
	}
	t.Logf("%s: rows %v, errors %v, external %v", file, counts, errs, external)
	if counts != [3]int{27, 27, 27} || errs != [3]int{13, 13, 9} || min(external[0], external[1], external[2]) < 10 {
		t.Fatal("replay counts")
	}
}

func sameBits[T Float](a, b []T) bool {
	for i := range a {
		if totalCmp(a[i], b[i]) != 0 {
			return false
		}
	}
	return len(a) == len(b)
}

func TestWeightedQuantileOracleAndErrors(t *testing.T) {
	t.Run("f64", func(t *testing.T) { wqReplay[float64](t, "weighted_quantile.tsv") })
	t.Run("f32", func(t *testing.T) { wqReplay[float32](t, "weighted_quantile_f32.tsv") })
}

func TestWeightedQuantileSortedChecksAndMedian(t *testing.T) {
	_, err := WeightedQuantileSorted([]float64{2, 1}, []float64{1, 1}, 0.5)
	wantInvalid(t, err, "data")
	x, w := []float64{9, 1, 4}, []float64{2, 1, 3}
	if m, err := WeightedMedian(x, w); err != nil || m != 4 || x[0] != 1 || w[1] != 3 {
		t.Errorf("median: %v %v %v %v", m, err, x, w)
	}
}
