package stats

import (
	"errors"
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
	t.Run("weighted_f64", func(t *testing.T) { weightedOracle[float64](t, "weighted_variance.tsv") })
	t.Run("weighted_f32", func(t *testing.T) { weightedOracle[float32](t, "weighted_variance_f32.tsv") })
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
		i, ok := map[string]int{"weighted_variance_frequency": 0, "weighted_variance_reliability": 1}[c[0]]
		if !ok {
			t.Fatalf("function: %s", c[0])
		}
		counts[i]++
		got, err := []func([]T, []T) (T, error){WeightedVarianceFrequency[T], WeightedVarianceReliability[T]}[i](x, w)
		if c[3] != "-" {
			failures[i]++
			if !errorOK(c[3], err) {
				t.Errorf("%v: %v", c, err)
			}
			continue
		}
		oracle, scale := num(c[4]), num(c[5])
		if err != nil || !within(abs(float64(got)-oracle), num(c[6])*float64(epsilon[T]())*scale) {
			t.Errorf("%v: %v %v", c, got, err)
		}
		if c[7] != "-" {
			external[i]++
			if !within(abs(num(c[7])-oracle), 1e-6*scale) {
				t.Errorf("external: %v", c)
			}
		}
	}
	t.Logf("%s: rows %v, errors %v, external %v", file, counts, failures, external)
	if counts != [2]int{22, 22} || failures != [2]int{11, 11} || external[0] < 6 || external[1] < 6 {
		t.Fatal("replay counts")
	}
}

// Given finite samples, moments obey shift, scale and permutation identities.
func momentProperties[T Float](t *testing.T) {
	t.Helper()
	x := []T{1.5, 2, 7.25, 3, 4.5, 11}
	shifted, scaled := make([]T, len(x)), make([]T, len(x))
	for i, v := range x {
		shifted[i], scaled[i] = v+1000, -2*v
	}
	y := []T{11, 3, 2, 7.25, 1.5, 4.5}
	m, e := Mean(x)
	if e != nil {
		t.Fatal(e)
	}
	got, e := Mean(shifted)
	momentClose(t, got, e, m+1000, 64)
	got, e = Mean(y)
	momentClose(t, got, e, m, 4)
	for _, b := range []Bias{BiasBiased, BiasCorrected} {
		for i, f := range []func([]T, Bias) (T, error){Variance[T], Skewness[T], Kurtosis[T]} {
			base, err := f(x, b)
			if err != nil {
				t.Fatal(err)
			}
			got, err := f(shifted, b)
			momentClose(t, got, err, base, 1024)
			got, err = f(y, b)
			momentClose(t, got, err, base, 4)
			factor := T(1)
			switch i {
			case 0:
				factor = 4
			case 1:
				factor = -1
			}
			got, err = f(scaled, b)
			momentClose(t, got, err, factor*base, 64)
		}
	}
}

func momentClose[T Float](t *testing.T, got T, err error, want T, k T) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
	if !(abs(got-want) <= k*epsilon[T]()*abs(want)) {
		t.Fatalf("got %v (%v), want %v", got, err, want)
	}
}

func TestMeanVarianceSkewnessKurtosisShiftAndScale(t *testing.T) {
	t.Run("f64", momentProperties[float64])
	t.Run("f32", momentProperties[float32])
}

// Given integer weights, expanding observations preserves weighted moments.
func weightedProperties[T Float](t *testing.T) {
	t.Helper()
	x, w := []T{1.5, 4, 9}, []T{1, 3, 2}
	repeated := []T{1.5, 4, 4, 4, 9, 9}
	y, wy := []T{9, 1.5, 4}, []T{2, 1, 3}
	mean, err := Mean(repeated)
	if err != nil {
		t.Fatal(err)
	}
	got, err := WeightedMean(x, w)
	momentClose(t, got, err, mean, 64)
	got, err = WeightedMean(y, wy)
	momentClose(t, got, err, mean, 64)
	for _, b := range []Bias{BiasBiased, BiasCorrected} {
		want, e := Variance(repeated, b)
		if e != nil {
			t.Fatal(e)
		}
		f := WeightedVariance[T]
		if b == BiasCorrected {
			f = WeightedVarianceFrequency[T]
		}
		got, e = f(x, w)
		momentClose(t, got, e, want, 64)
		got, e = f(y, wy)
		momentClose(t, got, e, want, 64)
	}
	want, err := Variance(x, BiasCorrected)
	if err != nil {
		t.Fatal(err)
	}
	got, err = WeightedVarianceReliability(x, []T{2, 2, 2})
	momentClose(t, got, err, want, 64)
	want, err = WeightedVarianceReliability(x, w)
	if err != nil {
		t.Fatal(err)
	}
	got, err = WeightedVarianceReliability(x, []T{4, 12, 8})
	momentClose(t, got, err, want, 64)
	biased, err := WeightedVariance(x, w)
	if err != nil {
		t.Fatal(err)
	}
	got, err = WeightedVarianceFrequency(x, w)
	momentClose(t, got, err, biased*6/5, 64)
	got, err = WeightedVarianceReliability(x, w)
	momentClose(t, got, err, biased*6/(6-T(14)/6), 64)
}

func TestWeightedMeanVarianceIntegerWeightsAndPermutation(t *testing.T) {
	t.Run("f64", weightedProperties[float64])
	t.Run("f32", weightedProperties[float32])
}

// Given invalid inputs, checks return the Rust error kind and argument in order.
func momentErrors[T Float](t *testing.T) {
	t.Helper()
	for _, b := range []Bias{BiasBiased, BiasCorrected} {
		constant := []T{0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1}
		v, e := Variance(constant, b)
		momentClose(t, v, e, T(0), 0)
		for _, f := range []func([]T, Bias) (T, error){Skewness[T], Kurtosis[T]} {
			_, e = f(constant, b)
			if !errorOK("NoValue", e) {
				t.Fatal(e)
			}
		}
	}
	for degree, f := range []func([]T, Bias) (T, error){Variance[T], Skewness[T], Kurtosis[T]} {
		_, e := f(make([]T, degree+1), BiasCorrected)
		if !errorOK("InvalidInput:data", e) {
			t.Fatal(degree, e)
		}
	}
	for _, x := range [][]T{nil, {1, T(math.NaN())}, {1, T(math.Inf(1))}, {T(math.Inf(-1))}} {
		_, e := Mean(x)
		var invalid *InvalidInputError
		if !errors.As(e, &invalid) || invalid.Name != "data" {
			t.Fatalf("Mean(%v): %v", x, e)
		}
	}
	weightedErrors[T](t)
}

func weightedErrors[T Float](t *testing.T) {
	t.Helper()
	for _, f := range []func([]T, []T) (T, error){WeightedMean[T], WeightedVariance[T], WeightedVarianceFrequency[T], WeightedVarianceReliability[T]} {
		for _, c := range []struct {
			x, w []T
			name string
		}{
			{nil, nil, "data"},
			{[]T{T(math.NaN())}, nil, "data"},
			{[]T{1, 2}, []T{1}, "weights"},
			{[]T{1, 2}, []T{0, 0}, "weights"},
			{[]T{1, 2}, []T{1, -1}, "weights"},
			{[]T{1, 2}, []T{1, T(math.NaN())}, "weights"},
			{[]T{1, 2}, []T{T(math.Inf(1)), 1}, "weights"},
		} {
			_, e := f(c.x, c.w)
			if !errorOK("InvalidInput:"+c.name, e) {
				t.Fatal(c, e)
			}
		}
	}
	for _, f := range []func([]T, []T) (T, error){WeightedVarianceFrequency[T], WeightedVarianceReliability[T]} {
		_, e := f([]T{2, 2}, []T{1, 0})
		if !errorOK("NoValue", e) {
			t.Fatal("denominator check precedes constant shortcut", e)
		}
		v, e := f([]T{2, 2}, []T{1, 1})
		momentClose(t, v, e, T(0), 0)
	}
}

func TestMeanVarianceSkewnessKurtosisConstantAndInvalidInputs(t *testing.T) {
	t.Run("f64", momentErrors[float64])
	t.Run("f32", momentErrors[float32])
}
