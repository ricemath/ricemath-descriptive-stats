package stats

import (
	"errors"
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

func estimates[T Float](t *testing.T, data []T, p T) [3]T {
	t.Helper()
	a, e1 := TrimmedMean(cp3(data), p)
	b, e2 := WinsorizedMean(cp3(data), p)
	c, e3 := HodgesLehmann(data, make([]T, len(data)*(len(data)+1)/2))
	if e1 != nil || e2 != nil || e3 != nil {
		t.Fatal(e1, e2, e3)
	}
	return [3]T{a, b, c}
}

// Given an unsorted sample, shifted, scaled or reversed, each estimate transforms accordingly.
func TestLocationShiftScalePermutation(t *testing.T) {
	data := []float64{2, 9, 4, 1, 7}
	shifted, scaled, reversed := make([]float64, 5), make([]float64, 5), make([]float64, 5)
	for i, v := range data {
		shifted[i], scaled[i], reversed[4-i] = v+50, v*3, v
	}
	base := estimates(t, data, 0.2)
	for name, c := range map[string]struct {
		got  [3]float64
		f, s float64
	}{"shift": {estimates(t, shifted, 0.2), 1, 50}, "scale": {estimates(t, scaled, 0.2), 3, 0}, "reverse": {estimates(t, reversed, 0.2), 1, 0}} {
		for i := range base {
			want := base[i]*c.f + c.s
			if abs(c.got[i]-want) > 1e-13*abs(want) {
				t.Errorf("%s %d: %v want %v", name, i, c.got[i], want)
			}
		}
	}
}

// Given symmetric data, all locations equal the centre; trimming removes an outlier.
func TestLocationSymmetryOutlierAndCutCount(t *testing.T) {
	for _, e := range estimates(t, []float64{1, 2, 3, 4, 5}, 0.2) {
		if abs(e-3) > 1e-14 {
			t.Errorf("symmetric: %v", e)
		}
	}
	a := estimates(t, []float64{1, 2, 3, 4, 5, 6, 7, 8, 9, 10}, 0.2)
	b := estimates(t, []float64{1, 2, 3, 4, 5, 6, 7, 8, 9, 1e6}, 0.2)
	if abs(a[0]-b[0]) > 1e-14 || b[2] >= 10 {
		t.Errorf("outlier: %v %v", a, b)
	}
	// Binary 0.3 and ten observations cut exactly two per end.
	d := []float64{0, 1, 2, 3, 4, 5, 6, 7, 20, 100}
	for _, f := range []func([]float64, float64) (float64, error){TrimmedMean[float64], WinsorizedMean[float64]} {
		if v, err := f(cp3(d), 0.3); err != nil || abs(v-4.5) > 1e-14 {
			t.Errorf("cut count: %v %v", v, err)
		}
	}
	if v, err := TrimmedMean([]float64{2, 9, 4, 1, 7}, 0); err != nil || abs(v-4.6) > 1e-14 {
		t.Errorf("zero proportion: %v %v", v, err)
	}
}

func wantInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Errorf("want InvalidInputError %q, got %v", name, err)
	}
}

// Given invalid inputs, the first invalid argument is reported without sorting.
func TestLocationInputOrderAndScratch(t *testing.T) {
	data := []float64{3, 1, 2}
	_, err := TrimmedMean(data, 0.5)
	wantInvalid(t, err, "proportion")
	_, err = WinsorizedMean(data, 0.5)
	wantInvalid(t, err, "proportion")
	if data[0] != 3 || data[1] != 1 || data[2] != 2 {
		t.Errorf("sorted before the check: %v", data)
	}
	_, err = HodgesLehmann(data, make([]float64, 5))
	wantInvalid(t, err, "scratch")
	_, err = TrimmedMean([]float64{nan()}, 0.5)
	wantInvalid(t, err, "data")
	_, err = WinsorizedMean([]float64{}, 0.5)
	wantInvalid(t, err, "data")
	_, err = HodgesLehmann([]float64{nan()}, nil)
	wantInvalid(t, err, "data")
	scratch := []float64{99, 99, 99, 99, 99, 99, 99, 99}
	if v, err := HodgesLehmann(data, scratch); err != nil || v != 2 || scratch[6] != 99 || scratch[7] != 99 {
		t.Errorf("surplus scratch: %v %v %v", v, err, scratch)
	}
}

// Given two samples, the shift is the median of the differences; errors name the input.
func TestHodgesLehmannShift(t *testing.T) {
	x, y := []float64{5, 6, 7}, []float64{1, 2}
	v, err := HodgesLehmannShift(x, y, make([]float64, 7))
	if err != nil || v != 4.5 {
		t.Errorf("shift: %v %v", v, err)
	}
	_, err = HodgesLehmannShift([]float64{}, y, nil)
	wantInvalid(t, err, "x")
	_, err = HodgesLehmannShift(x, []float64{nan()}, nil)
	wantInvalid(t, err, "y")
	_, err = HodgesLehmannShift(x, y, make([]float64, 5))
	wantInvalid(t, err, "scratch")
	_, err = HodgesLehmannShift([]float64{1.7e308}, []float64{-1.7e308}, make([]float64, 1))
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Errorf("overflow: %v", err)
	}
}
