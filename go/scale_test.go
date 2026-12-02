package stats

import (
	"errors"
	"math"
	"slices"
	"testing"
)

func scaleFunctions[T Float]() []func([]T, []T) (T, error) {
	return []func([]T, []T) (T, error){Mad[T], MadNormal[T], Sn[T], Qn[T]}
}

func scaleReplay[T Float](t *testing.T) {
	names := []string{"mad", "mad_normal", "sn", "qn"}
	errs := []int{3, 3, 4, 5}
	if is32[T]() {
		errs = []int{5, 5, 6, 6}
	}
	for i, f := range scaleFunctions[T]() {
		replayAll(t, names[i], func(x, _ []T, _ [5]T) (out[T], error) {
			return ret(f(slices.Clone(x), make([]T, max(2*len(x), len(x)*max(0, len(x)-1)/2))))
		}, 17, errs[i])
	}
}

func TestMadMadNormalSnQnReplay(t *testing.T) {
	t.Run("f64", scaleReplay[float64])
	t.Run("f32", scaleReplay[float32])
}

func scalesGo(t *testing.T, data []float64) []float64 {
	t.Helper()
	results := make([]float64, 4)
	for i, f := range scaleFunctions[float64]() {
		v, err := f(slices.Clone(data), make([]float64, max(2*len(data), len(data)*len(data))))
		if err != nil {
			t.Fatal(err)
		}
		results[i] = v
	}
	return results
}

func TestMadSnQnProperties(t *testing.T) {
	data := []float64{2, 9, 4, 1, 7, 3}
	before := scalesGo(t, data)
	for _, c := range []struct {
		name   string
		data   []float64
		factor float64
	}{
		{"shift", []float64{1002, 1009, 1004, 1001, 1007, 1003}, 1},
		{"negative scale", []float64{-6, -27, -12, -3, -21, -9}, 3},
		{"permutation", []float64{7, 3, 1, 4, 9, 2}, 1},
	} {
		t.Run(c.name, func(t *testing.T) {
			for i, v := range scalesGo(t, c.data) {
				if math.Abs(v-before[i]*c.factor) > 1e-14*c.factor*before[i] {
					t.Errorf("scale %d: %g", i, v)
				}
			}
		})
	}
	a := scalesGo(t, []float64{1, 2, 3, 4, 5, 6, 7, 8, 9})
	b := scalesGo(t, []float64{1, 2, 3, 4, 5, 6, 7, 8, 1e9})
	for i, v := range a {
		if b[i] >= 2*v || v >= 2*b[i] {
			t.Error("unbounded outlier effect")
		}
	}
	if before[1] != before[0]*MadNormalConstant {
		t.Error("normal MAD constant")
	}
}

func TestMadSnQnInputErrors(t *testing.T) {
	for i, f := range scaleFunctions[float64]() {
		for _, data := range [][]float64{nil, {math.NaN()}, {math.Inf(1), 1}} {
			_, err := f(data, nil)
			wantInvalid(t, err, "data")
		}
		if i >= 2 {
			_, err := f([]float64{1}, nil)
			wantInvalid(t, err, "data")
		}
		_, err := f([]float64{1, 2}, nil)
		wantInvalid(t, err, "scratch")
	}
}

func TestMadSnQnScratchAndMutation(t *testing.T) {
	for i, f := range scaleFunctions[float64]() {
		data := []float64{9, 1, 4}
		scratch := []float64{99, 99, 99, 99, 99, 99, 99}
		if _, err := f(data, scratch); err != nil {
			t.Fatal(err)
		}
		want := []float64{9, 1, 4}
		need := 3
		if i < 2 {
			want = []float64{1, 4, 9}
		}
		if i == 2 {
			need = 6
		}
		if !slices.Equal(data, want) {
			t.Error("data mutation", i, data)
		}
		for _, v := range scratch[need:] {
			if v != 99 {
				t.Error("scratch suffix", i)
			}
		}
	}
}

func scaleOverflow[T Float](t *testing.T, largest T) {
	t.Helper()
	for _, f := range scaleFunctions[T]()[:2] {
		for _, data := range [][]T{{-largest, largest, largest}, {largest, -largest, -largest}} {
			if v, err := f(data, make([]T, 3)); err != nil || v != 0 {
				t.Errorf("finite MAD: %v %v", v, err)
			}
		}
	}
	for _, f := range scaleFunctions[T]()[1:] {
		_, err := f([]T{-largest, largest}, make([]T, 4))
		var e *NoValueError
		if !errors.As(err, &e) {
			t.Errorf("want NoValueError, got %v", err)
		}
	}
}

func TestMadSnQnOverflow(t *testing.T) {
	t.Run("f64", func(t *testing.T) { scaleOverflow(t, math.MaxFloat64) })
	t.Run("f32", func(t *testing.T) { scaleOverflow(t, float32(math.MaxFloat32)) })
}
