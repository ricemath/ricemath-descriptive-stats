package stats

import (
	"math"
	"strings"
	"testing"
)

func nan() float64 { return math.NaN() }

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

var quantileData = []float64{3, 1, 4, 1, 5, 9, 2, 6}

func allTypes() []QuantileType {
	var out []QuantileType
	for i := uint32(1); i <= 9; i++ {
		k, _ := QuantileTypeFromNumber(i)
		out = append(out, k)
	}
	return out
}

func qOf(t *testing.T, data []float64, p float64, k QuantileType) float64 {
	t.Helper()
	v, err := Quantile(append([]float64(nil), data...), p, k)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given every type, quantiles are monotone in p, equal min and max at the ends, and
// the unsorted form equals the sorted form.
func TestQuantileMonotoneEndsAndSortedForm(t *testing.T) {
	sorted := append([]float64(nil), quantileData...)
	_ = SortValues(sorted)
	for _, k := range allTypes() {
		prev := math.Inf(-1)
		for i := 0; i <= 20; i++ {
			p := float64(i) / 20
			v := qOf(t, quantileData, p, k)
			s, err := QuantileSorted(sorted, p, k)
			if v < prev || err != nil || s != v {
				t.Errorf("%v p=%v: %v %v %v", k, p, v, s, err)
			}
			prev = v
		}
		if qOf(t, quantileData, 0, k) != 1 || qOf(t, quantileData, 1, k) != 9 {
			t.Errorf("%v: ends", k)
		}
	}
}

// Given a shift and scale, the quantile moves with it and the IQR ignores the shift.
func TestQuantileShiftScaleAndIqr(t *testing.T) {
	moved, shifted := make([]float64, len(quantileData)), make([]float64, len(quantileData))
	for i, x := range quantileData {
		moved[i], shifted[i] = 10+4*x, x+100
	}
	want := 10 + 4*qOf(t, quantileData, 0.37, QuantileTypeType7)
	if got := qOf(t, moved, 0.37, QuantileTypeType7); abs(got-want) > 1e-14*abs(want) {
		t.Errorf("%v %v", got, want)
	}
	for _, k := range allTypes() {
		a, e1 := Iqr(append([]float64(nil), quantileData...), k)
		b, e2 := Iqr(append([]float64(nil), shifted...), k)
		if e1 != nil || e2 != nil || abs(a-b) > 1e-12 {
			t.Errorf("%v: %v %v", k, a, b)
		}
	}
	ten := []float64{1, 2, 3, 4, 5, 6, 7, 8, 9, 10}
	if qOf(t, ten, 0.1, QuantileTypeType1) != 2 || qOf(t, ten, 0.3, QuantileTypeType1) != 3 {
		t.Error("type 1 exact product")
	}
}

func TestQuantileInputErrorsNameTheArgument(t *testing.T) {
	_, err := QuantileSorted(quantileData, 0.5, QuantileTypeType7)
	wantInvalid(t, err, "data")
	_, err = Quantile(append([]float64(nil), quantileData...), 1.5, QuantileTypeType7)
	wantInvalid(t, err, "p")
	_, err = Iqr([]float64{}, QuantileTypeType7)
	wantInvalid(t, err, "data")
}

func wqProperties[T Float](t *testing.T) {
	t.Helper()
	data, weights := []T{9, 1, 4}, []T{2, 1, 3}
	repeated := []T{1, 4, 4, 4, 9, 9}
	prev := T(-1)
	for _, p := range []T{0, 0.1, 0.25, 0.3, 0.5, 0.7, 1} {
		cp := func(s []T) []T { return append([]T(nil), s...) }
		got, err := WeightedQuantile(cp(data), cp(weights), p)
		want, _ := Quantile(cp(repeated), p, QuantileTypeType1)
		plain, _ := WeightedQuantile(cp(data), []T{1, 1, 1}, p)
		wantPlain, _ := Quantile(cp(data), p, QuantileTypeType1)
		scaled, _ := WeightedQuantile(cp(data), []T{8, 4, 12}, p)
		rd, rw := []T{4, 1, 9}, []T{3, 1, 2}
		rev, _ := WeightedQuantile(rd, rw, p)
		if err != nil || got != want || plain != wantPlain || scaled != got || rev != got || got < prev {
			t.Errorf("p=%v: %v %v %v %v %v %v", p, got, want, plain, wantPlain, scaled, rev)
		}
		prev = got
	}
	x, w := cp3(data), cp3(weights)
	if m, err := WeightedMedian(x, w); err != nil || m != 4 || x[0] != 1 || x[1] != 4 || x[2] != 9 || w[0] != 1 || w[1] != 3 || w[2] != 2 {
		t.Errorf("median: %v %v %v %v", m, err, x, w)
	}
	if m, err := WeightedQuantileSorted(x, w, 0.5); err != nil || m != 4 {
		t.Errorf("sorted: %v %v", m, err)
	}
}

func cp3[T Float](s []T) []T { return append([]T(nil), s...) }

func TestWeightedQuantileProperties(t *testing.T) {
	t.Run("f64", wqProperties[float64])
	t.Run("f32", wqProperties[float32])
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

func TestWeightedQuantileSortedChecksAndPairSortShapes(t *testing.T) {
	_, err := WeightedQuantileSorted([]float64{2, 1}, []float64{1, 1}, 0.5)
	wantInvalid(t, err, "data")
	_, err = WeightedQuantileSorted([]float64{1, 2}, []float64{1}, 0.5)
	wantInvalid(t, err, "weights")
	for n := 1; n < 65; n++ {
		x := make([]float64, n)
		for i := range x {
			x[i] = float64(n - i)
		}
		w := cp3(x)
		if _, err := WeightedQuantile(x, w, 0.5); err != nil {
			t.Fatal(err)
		}
		for i := range x {
			if x[i] != w[i] || (i > 0 && x[i-1] >= x[i]) {
				t.Fatalf("n=%d: %v %v", n, x, w)
			}
		}
	}
	if !strings.Contains(ErrInvalidInput.Error(), "invalid") {
		t.Fatal("sentinel")
	}
}
