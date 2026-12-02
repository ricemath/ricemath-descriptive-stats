package stats

import (
	"errors"
	"math"
	"testing"
)

func replayLocation[T Float](t *testing.T) {
	t.Helper()
	tm := func(x, _ []T, a [5]T) (out[T], error) { v, e := TrimmedMean(cp3(x), a[0]); return val(v), e }
	wm := func(x, _ []T, a [5]T) (out[T], error) { v, e := WinsorizedMean(cp3(x), a[0]); return val(v), e }
	hl := func(x, _ []T, _ [5]T) (out[T], error) {
		v, e := HodgesLehmann(x, make([]T, len(x)*(len(x)+1)/2))
		return val(v), e
	}
	te, he := 5, 3
	if is32[T]() {
		te, he = 12, 5
	}
	replayAll(t, "trimmed_mean", tm, 68, te)
	replayAll(t, "winsorized_mean", wm, 68, te)
	replayAll(t, "hodges_lehmann", hl, 16, he)
}

func TestLocationReplay(t *testing.T) {
	t.Run("f64", replayLocation[float64])
	t.Run("f32", replayLocation[float32])
}

func wantInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Errorf("want InvalidInputError %q, got %v", name, err)
	}
}

// Given invalid inputs, the first invalid argument is named and data stays unsorted.
func TestTrimmedMeanErrorsAndHodgesLehmannShift(t *testing.T) {
	data := []float64{3, 1, 2}
	_, err := TrimmedMean(data, 0.5)
	wantInvalid(t, err, "proportion")
	if data[0] != 3 {
		t.Errorf("sorted before the check: %v", data)
	}
	_, err = WinsorizedMean([]float64{}, 0.5)
	wantInvalid(t, err, "data")
	_, err = HodgesLehmann(data, make([]float64, 5))
	wantInvalid(t, err, "scratch")
	v, err := HodgesLehmannShift([]float64{5, 6, 7}, []float64{1, 2}, make([]float64, 7))
	if err != nil || v != 4.5 {
		t.Errorf("shift: %v %v", v, err)
	}
	_, err = HodgesLehmannShift(data, []float64{math.NaN()}, nil)
	wantInvalid(t, err, "y")
	_, err = HodgesLehmannShift([]float64{1.7e308}, []float64{-1.7e308}, make([]float64, 1))
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Errorf("overflow: %v", err)
	}
}
