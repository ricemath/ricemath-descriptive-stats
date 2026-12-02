package stats

import (
	"math"
	"testing"
)

func replayMoments[T Float](t *testing.T) {
	t.Helper()
	for _, c := range []struct {
		name       string
		f          replayFunc[T]
		rows, errs int
	}{
		{"mean", func(x, y []T, a [5]T) (out[T], error) { v, e := Mean(x); return val(v), e }, 17, 3},
		{"variance", func(x, y []T, a [5]T) (out[T], error) { v, e := Variance(x, bias(t, a[0])); return val(v), e }, 32, 9},
		{"skewness", func(x, y []T, a [5]T) (out[T], error) { v, e := Skewness(x, bias(t, a[0])); return val(v), e }, 34, 11},
		{"kurtosis", func(x, y []T, a [5]T) (out[T], error) { v, e := Kurtosis(x, bias(t, a[0])); return val(v), e }, 34, 12},
		{"weighted_mean", func(x, y []T, a [5]T) (out[T], error) { v, e := WeightedMean(x, y); return val(v), e }, 7, 4},
		{"weighted_variance", func(x, y []T, a [5]T) (out[T], error) { v, e := WeightedVariance(x, y); return val(v), e }, 7, 4},
	} {
		if is32[T]() {
			switch c.name {
			case "mean":
				c.errs = 4
			case "variance":
				c.rows = 34
			case "skewness":
				c.errs = 17
			case "kurtosis":
				c.errs = 18
			}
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
		list := func(s string) []T {
			if s == "-" {
				return nil
			}
			return parseList[T](s)
		}
		x, w := list(c[1]), list(c[2])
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

func momentClose[T Float](t *testing.T, got, want T, err error, relative, absolute T) {
	t.Helper()
	if err != nil || !within(float64(abs(got-want)), float64(absolute+T(relative*abs(want)))) {
		t.Fatalf("got %v (%v), want %v", got, err, want)
	}
}

func weightedProperties[T Float](t *testing.T) {
	x, w := []T{1.5, 4, 9}, []T{1, 3, 2}
	repeated := []T{1.5, 4, 4, 4, 9, 9}
	bound := 64 * epsilon[T]()
	want, e := Variance(repeated, BiasCorrected)
	if e != nil {
		t.Fatal(e)
	}
	got, e := WeightedVarianceFrequency(x, w)
	momentClose(t, got, want, e, bound, 0)
	want, e = Variance(x, BiasCorrected)
	if e != nil {
		t.Fatal(e)
	}
	got, e = WeightedVarianceReliability(x, []T{2, 2, 2})
	momentClose(t, got, want, e, bound, 0)
	want, e = WeightedVarianceReliability(x, w)
	if e != nil {
		t.Fatal(e)
	}
	got, e = WeightedVarianceReliability(x, mapSlice(w, func(v T) T { return v * 4 }))
	momentClose(t, got, want, e, bound, 0)
	var total, squares T
	for _, v := range w {
		total += v
		squares += v * v
	}
	v, e := WeightedVariance(x, w)
	if e != nil {
		t.Fatal(e)
	}
	got, e = WeightedVarianceFrequency(x, w)
	momentClose(t, got, v*total/(total-1), e, bound, 0)
	got, e = WeightedVarianceReliability(x, w)
	momentClose(t, got, v*total/(total-squares/total), e, bound, 0)
}

func TestWeightedVarianceProperties(t *testing.T) {
	t.Run("f64", weightedProperties[float64])
	t.Run("f32", weightedProperties[float32])
}

func TestMeanVarianceSkewnessKurtosisShiftAndScale(t *testing.T) {
	x := []float64{1.5, 2, 7.25, 3, 4.5, 11}
	shifted := mapSlice(x, func(v float64) float64 { return v + 1000 })
	scaled := mapSlice(x, func(v float64) float64 { return -2 * v })
	m, e := Mean(x)
	if e != nil {
		t.Fatal(e)
	}
	got, e := Mean(shifted)
	momentClose(t, got, m+1000, e, 1e-14, 0)
	for _, b := range []Bias{BiasBiased, BiasCorrected} {
		for _, c := range []struct {
			f                         func([]float64, Bias) (float64, error)
			scale, relative, absolute float64
		}{
			{Variance[float64], 4, 1e-12, 0}, {Skewness[float64], -1, 0, 1e-10}, {Kurtosis[float64], 1, 0, 1e-10},
		} {
			want, e := c.f(x, b)
			if e != nil {
				t.Fatal(e)
			}
			got, e := c.f(shifted, b)
			momentClose(t, got, want, e, c.relative, c.absolute)
			got, e = c.f(scaled, b)
			momentClose(t, got, want*c.scale, e, min(c.relative, 1e-14), c.absolute)
		}
	}
}

func TestMeanVarianceIntegerWeightsAndPermutation(t *testing.T) {
	x, w := []float64{1.5, 4, 9}, []float64{1, 3, 2}
	y, wy := []float64{9, 1.5, 4}, []float64{2, 1, 3}
	repeated := []float64{1.5, 4, 4, 4, 9, 9}
	want, e := Mean(repeated)
	if e != nil {
		t.Fatal(e)
	}
	got, e := WeightedMean(x, w)
	momentClose(t, got, want, e, 1e-14, 0)
	want, e = Variance(repeated, BiasBiased)
	if e != nil {
		t.Fatal(e)
	}
	got, e = WeightedVariance(x, w)
	momentClose(t, got, want, e, 1e-14, 0)
	want, e = Mean(x)
	if e != nil {
		t.Fatal(e)
	}
	got, e = Mean(y)
	momentClose(t, got, want, e, 4*epsilon[float64](), 0)
	for _, f := range []func([]float64, []float64) (float64, error){WeightedMean[float64], WeightedVariance[float64]} {
		want, e = f(x, w)
		if e != nil {
			t.Fatal(e)
		}
		got, e = f(y, wy)
		momentClose(t, got, want, e, 4*epsilon[float64](), 0)
	}
	for _, b := range []Bias{BiasBiased, BiasCorrected} {
		for _, f := range []func([]float64, Bias) (float64, error){Variance[float64], Skewness[float64], Kurtosis[float64]} {
			want, e = f([]float64{1.5, 2, 7.25, 3, 4.5, 11}, b)
			if e != nil {
				t.Fatal(e)
			}
			got, e = f([]float64{11, 3, 2, 7.25, 1.5, 4.5}, b)
			momentClose(t, got, want, e, 4*epsilon[float64](), 0)
		}
	}
}

func momentInvalid[T Float](t *testing.T) {
	x := []T{0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1}
	for _, b := range []Bias{BiasBiased, BiasCorrected} {
		got, e := Variance(x, b)
		momentClose(t, got, 0, e, 0, 0)
		for _, f := range []func([]T, Bias) (T, error){Skewness[T], Kurtosis[T]} {
			if _, e := f(x, b); !errorOK("NoValue", e) {
				t.Fatal(e)
			}
		}
	}
	if _, e := Kurtosis([]T{1, 2, 3}, BiasCorrected); !isInvalid(e, "data") {
		t.Fatal(e)
	}
	for _, f := range []func([]T, []T) (T, error){WeightedMean[T], WeightedVariance[T], WeightedVarianceFrequency[T], WeightedVarianceReliability[T]} {
		if _, e := f([]T{1, 2}, []T{1}); !isInvalid(e, "weights") {
			t.Fatal(e)
		}
		if _, e := f([]T{T(math.NaN())}, nil); !isInvalid(e, "data") {
			t.Fatal(e)
		}
	}
	for _, x := range [][]T{nil, {T(math.NaN())}, {T(math.Inf(1))}, {T(math.Inf(-1))}} {
		if _, e := Mean(x); !isInvalid(e, "data") {
			t.Fatal(e)
		}
	}
}

func TestMeanVarianceConstantAndInvalidInputs(t *testing.T) {
	t.Run("f64", momentInvalid[float64])
	t.Run("f32", momentInvalid[float32])
}
