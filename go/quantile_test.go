package stats

import "testing"

func ret[T Float](v T, e error) (out[T], error) { return val(v), e }

func replayQuantile[T Float](t *testing.T) {
	t.Helper()
	q := func(x, _ []T, a [5]T) (out[T], error) { return ret(Quantile(cp3(x), a[0], quantileType(t, a[1]))) }
	qs := func(x, _ []T, a [5]T) (out[T], error) { return ret(QuantileSorted(x, a[0], quantileType(t, a[1]))) }
	iq := func(x, _ []T, a [5]T) (out[T], error) { return ret(Iqr(cp3(x), quantileType(t, a[0]))) }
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

func wqReplay[T Float](t *testing.T, file string) {
	t.Helper()
	var counts, errs [3]int
	for _, c := range dataRows(t, file) {
		for _, j := range []int{1, 2} {
			if c[j] == "-" {
				c[j] = ""
			}
		}
		x, w, p := parseList[T](c[1]), parseList[T](c[2]), fromF64[T](num(c[3]))
		var got T
		var err error
		i := map[string]int{"weighted_quantile": 0, "weighted_quantile_sorted": 1, "weighted_median": 2}[c[0]]
		switch i {
		case 0:
			got, err = WeightedQuantile(x, w, p)
		case 1:
			got, err = WeightedQuantileSorted(x, w, p)
		default:
			got, err = WeightedMedian(x, w)
		}
		counts[i]++
		if c[4] != "-" {
			errs[i]++
			if !errorOK(c[4], err) {
				t.Errorf("%v: %v", c, err)
			}
		} else if oracle, scale := num(c[5]), num(c[6]); err != nil || !within(abs(float64(got)-oracle), num(c[7])*float64(epsilon[T]())*scale) {
			t.Errorf("%v: %v %v", c, got, err)
		}
	}
	t.Logf("%s: rows %v, errors %v", file, counts, errs)
	if counts != [3]int{27, 27, 27} || errs != [3]int{13, 13, 9} {
		t.Fatal("replay counts")
	}
}

func TestWeightedQuantileOracleAndErrors(t *testing.T) {
	t.Run("f64", func(t *testing.T) { wqReplay[float64](t, "weighted_quantile.tsv") })
	t.Run("f32", func(t *testing.T) { wqReplay[float32](t, "weighted_quantile_f32.tsv") })
}

func TestWeightedMedianSortsPairs(t *testing.T) {
	x, w := []float64{9, 1, 4}, []float64{2, 1, 3}
	if m, err := WeightedMedian(x, w); err != nil || m != 4 || x[0] != 1 || w[1] != 3 {
		t.Errorf("median: %v %v %v %v", m, err, x, w)
	}
}
