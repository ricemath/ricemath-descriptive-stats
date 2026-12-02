package stats

import (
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
