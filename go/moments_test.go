package stats

import (
	"math"
	"testing"
)

func replayMoments[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name                       string
		f                          replayFunc[T]
		rows, errs, rows32, errs32 int
	}{
		{"mean", func(x, _ []T, _ [5]T) (out[T], error) { v, e := Mean(x); return val(v), e }, 17, 3, 17, 4},
		{"variance", func(x, _ []T, a [5]T) (out[T], error) { v, e := Variance(x, bias(t, a[0])); return val(v), e }, 32, 9, 34, 9},
		{"skewness", func(x, _ []T, a [5]T) (out[T], error) { v, e := Skewness(x, bias(t, a[0])); return val(v), e }, 34, 11, 34, 17},
		{"kurtosis", func(x, _ []T, a [5]T) (out[T], error) { v, e := Kurtosis(x, bias(t, a[0])); return val(v), e }, 34, 12, 34, 18},
		{"weighted_mean", func(x, y []T, _ [5]T) (out[T], error) { v, e := WeightedMean(x, y); return val(v), e }, 7, 4, 7, 4},
		{"weighted_variance", func(x, y []T, _ [5]T) (out[T], error) { v, e := WeightedVariance(x, y); return val(v), e }, 7, 4, 7, 4},
	} {
		if is32[T]() {
			c.rows, c.errs = c.rows32, c.errs32
		}
		replayAll(t, c.name, c.f, c.rows, c.errs)
	}
}

func TestMeanVarianceSkewnessKurtosisReplay(t *testing.T) {
	t.Run("f64", replayMoments[float64])
	t.Run("f32", replayMoments[float32])
}

func weightedOracle[T Float](t *testing.T, file string) {
	t.Helper()
	var counts, failures, external [2]int
	for _, c := range dataRows(t, file) {
		if len(c) != 8 {
			t.Fatalf("row shape: %v", c)
		}
		for j := 1; j <= 2; j++ {
			if c[j] == "-" {
				c[j] = ""
			}
		}
		x, w := parseList[T](c[1]), parseList[T](c[2])
		i := 0
		f := WeightedVarianceFrequency[T]
		if c[0] == "weighted_variance_reliability" {
			i = 1
			f = WeightedVarianceReliability[T]
		} else if c[0] != "weighted_variance_frequency" {
			t.Fatalf("function: %s", c[0])
		}
		counts[i]++
		got, err := f(x, w)
		if c[3] != "-" {
			failures[i]++
			if !errorOK(c[3], err) {
				t.Errorf("%v: %v", c, err)
			}
			continue
		}
		oracle, scale := num(c[4]), num(c[5])
		if err != nil || !within(math.Abs(float64(got)-oracle), num(c[6])*float64(epsilon[T]())*scale) {
			t.Errorf("%v: %v %v", c, got, err)
		}
		if c[7] != "-" {
			external[i]++
			if !within(math.Abs(num(c[7])-oracle), 1e-6*scale) {
				t.Errorf("external: %v", c)
			}
		}
	}
	t.Logf("%s: rows %v, errors %v, external %v", file, counts, failures, external)
	if counts != [2]int{22, 22} || failures != [2]int{11, 11} || external[0] < 6 || external[1] < 6 {
		t.Fatal("replay counts")
	}
}

func TestWeightedVarianceOracleAndErrors(t *testing.T) {
	t.Run("f64", func(t *testing.T) { weightedOracle[float64](t, "weighted_variance.tsv") })
	t.Run("f32", func(t *testing.T) { weightedOracle[float32](t, "weighted_variance_f32.tsv") })
}
