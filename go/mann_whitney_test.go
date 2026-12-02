package stats

import "testing"

func mwReplay[T Float](t *testing.T, errs int) {
	replayAll(t, "mann_whitney", func(x, y []T, a [5]T) (out[T], error) {
		r, e := MannWhitney(x, y, alternative(t, a[0]), method(t, a[1]), flag(t, a[2]), make([]T, len(x)+len(y)+len(x)*len(y)/2+1))
		return tst(r), e
	}, 148-errs, errs)
}

func TestMannWhitneyReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { mwReplay[float64](t, 26) })
	t.Run("f32", func(t *testing.T) { mwReplay[float32](t, 32) })
}
