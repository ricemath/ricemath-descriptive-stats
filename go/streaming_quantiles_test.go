package stats

import (
	"errors"
	"math"
	"slices"
	"testing"
)

// lcg is the same generator as tests/streaming_quantiles.rs, so Go replays the same data.
type lcg uint64

func (g *lcg) unit() float64 {
	*g = *g*6364136223846793005 + 1442695040888963407
	return (float64(uint32(uint64(*g)>>32)) + 0.5) / 4294967296.0
}

func (g *lcg) normal() float64 {
	a, b := g.unit(), g.unit()
	return math.Sqrt(-2*math.Log(a)) * math.Cos(2*math.Pi*b)
}

var sketchKinds = []string{"uniform", "normal", "long-tail", "constant", "two-group"}

func sketchData(kind string, n int) []float64 {
	g := lcg(12345)
	out := make([]float64, n)
	for i := range out {
		switch kind {
		case "uniform":
			out[i] = 1 + 999*g.unit()
		case "normal":
			out[i] = 50 * g.normal()
		case "long-tail":
			out[i] = math.Exp(2 * g.normal())
		case "constant":
			out[i] = 7.25
		default:
			if i%2 == 0 {
				out[i] = 100 + g.normal()
			} else {
				out[i] = -10000 + 5*g.normal()
			}
		}
	}
	return out
}

// exactQuantile is the order statistic of rank ceil(q n).
func exactQuantile(sorted []float64, q float64) float64 {
	n := float64(len(sorted))
	rank := len(sorted)
	for r := 1; r <= len(sorted); r++ {
		if float64(r) >= q*n {
			rank = r
			break
		}
	}
	return sorted[rank-1]
}

func newSketch(t *testing.T) *QuantileSketch[float64] {
	t.Helper()
	s, err := NewQuantileSketch[float64](0.01, 1e-3, 2000)
	if err != nil {
		t.Fatal(err)
	}
	return s
}

func TestSketchQuantilesWithinStatedError(t *testing.T) {
	for _, kind := range sketchKinds {
		xs := sketchData(kind, 20000)
		s := newSketch(t)
		if err := s.PushSlice(xs); err != nil {
			t.Fatal(err)
		}
		sorted := slices.Clone(xs)
		slices.Sort(sorted)
		for _, q := range []float64{0.01, 0.5, 0.95, 0.99} {
			got, err := s.Quantile(q)
			if err != nil || !got.BoundHolds {
				t.Fatalf("%s %v: %v %v", kind, q, got, err)
			}
			want := exactQuantile(sorted, q)
			if math.Abs(got.Value-want) > s.RelativeError()*math.Abs(want)*(1+1e-9) {
				t.Errorf("%s q=%v: got %v want %v", kind, q, got.Value, want)
			}
		}
	}
}

func TestSketchMergeEqualsOnePass(t *testing.T) {
	for _, kind := range sketchKinds {
		xs := sketchData(kind, 5000)
		// Splits: middle, empty first part, empty second part, one value.
		for _, cut := range []int{1777, 0, len(xs), 1, len(xs) - 1} {
			whole, a, b := newSketch(t), newSketch(t), newSketch(t)
			mustNil(t, whole.PushSlice(xs))
			mustNil(t, a.PushSlice(xs[:cut]))
			mustNil(t, b.PushSlice(xs[cut:]))
			mustNil(t, a.Merge(b))
			if a.Count() != whole.Count() {
				t.Fatalf("%s cut %d: count", kind, cut)
			}
			for i := 0; i <= 100; i++ {
				q := float64(i) / 100
				g, err1 := a.Quantile(q)
				if err1 != nil {
					t.Fatal(err1)
				}
				w, err2 := whole.Quantile(q)
				if err2 != nil {
					t.Fatal(err2)
				}
				if g != w {
					t.Fatalf("%s cut %d q=%v: %v vs %v", kind, cut, q, g, w)
				}
			}
		}
	}
}

func mustNil(t *testing.T, err error) {
	t.Helper()
	if err != nil {
		t.Fatal(err)
	}
}

func TestSketchSkipFormIgnoresSkippedValues(t *testing.T) {
	xs := sketchData("normal", 1000)
	dirty := slices.Clone(xs)
	dirty = slices.Insert(dirty, 3, math.NaN(), math.Inf(1), math.Inf(-1))
	clean, skipping := newSketch(t), newSketch(t)
	mustNil(t, clean.PushSlice(xs))
	n, err := skipping.PushSliceSkipping(dirty)
	if err != nil || n != 3 {
		t.Fatalf("skipped %d, %v", n, err)
	}
	for i := 0; i <= 20; i++ {
		q := float64(i) / 20
		g, err1 := skipping.Quantile(q)
		if err1 != nil {
			t.Fatal(err1)
		}
		w, err2 := clean.Quantile(q)
		if err2 != nil {
			t.Fatal(err2)
		}
		if g != w {
			t.Fatalf("q=%v: %v vs %v", q, g, w)
		}
	}
	strict := newSketch(t)
	if err := strict.PushSlice(dirty); !errors.Is(err, ErrInvalidInput) || strict.Count() != 0 {
		t.Fatalf("strict form must fail and leave the state unchanged: %v", err)
	}
}

func TestSketchReportsInvalidParameters(t *testing.T) {
	bad := []struct {
		re, m float64
		bins  int
	}{{0, 1, 5}, {1, 1, 5}, {math.NaN(), 1, 5}, {0.01, 0, 5}, {0.01, math.Inf(1), 5}, {0.01, 1, 0}, {1e-300, 1, 5}, {0.01, 1, 1 << 20}}
	for _, c := range bad {
		if s, err := NewQuantileSketch[float64](c.re, c.m, c.bins); !errors.Is(err, ErrInvalidInput) || s != nil {
			t.Errorf("%+v: got %v", c, err)
		}
	}
	a, err1 := NewQuantileSketch[float64](0.01, 1, 10)
	if err1 != nil {
		t.Fatal(err1)
	}
	b, err2 := NewQuantileSketch[float64](0.01, 1, 11)
	if err2 != nil {
		t.Fatal(err2)
	}
	if err := a.Merge(b); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("merge of different memory: %v", err)
	}
	if _, err := a.Quantile(0.5); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("empty quantile: %v", err)
	}
	mustNil(t, a.Push(1))
	if _, err := a.Quantile(1.5); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("q above 1: %v", err)
	}
	if err := a.Push(math.NaN()); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("NaN: %v", err)
	}
}

func TestSketchOutsideRangeAndReset(t *testing.T) {
	s, err1 := NewQuantileSketch[float64](0.05, 1, 10)
	if err1 != nil {
		t.Fatal(err1)
	}
	mustNil(t, s.PushSlice([]float64{1e-9, 1e9, -1e9, 0}))
	if s.OutsideCount() != 3 || s.Count() != 4 {
		t.Fatalf("outside %d count %d", s.OutsideCount(), s.Count())
	}
	if q, e := s.Quantile(1); e != nil {
		t.Fatal(e)
	} else if q.BoundHolds {
		t.Error("a quantile in the outside range must not claim the bound")
	}
	s.Reset()
	if s.Count() != 0 {
		t.Error("reset")
	}
}

func histEdges() []float64 { return []float64{-10, -1, 0, 1, 2.5, 10} }

func histData() []float64 {
	g := lcg(99)
	xs := make([]float64, 3000, 3006)
	for i := range xs {
		xs[i] = 4 * g.normal()
	}
	return append(xs, -10, 10, -11, 11, 0, 1) // edges, and values outside
}

func TestHistogramReplayAgainstDirectCount(t *testing.T) {
	xs := histData()
	e := histEdges()
	h, err := NewRunningHistogram(e)
	mustNil(t, err)
	mustNil(t, h.PushSlice(xs))
	want := make([]uint64, len(e)-1)
	var below, above uint64
	for _, x := range xs { // direct count, a different method: linear scan
		switch {
		case x < e[0]:
			below++
		case x > e[len(e)-1]:
			above++
		default:
			for i := len(want) - 1; i >= 0; i-- {
				if x >= e[i] {
					want[i]++
					break
				}
			}
		}
	}
	if !slices.Equal(h.Counts(), want) || h.Below() != below || h.Above() != above || h.Count() != uint64(len(xs)) {
		t.Fatalf("counts %v want %v", h.Counts(), want)
	}
	d, err := h.Density()
	mustNil(t, err)
	for i, c := range want {
		w := float64(c) / (float64(len(xs)) * (e[i+1] - e[i]))
		if math.Abs(d[i]-w) > 1e-15*math.Max(1, w) {
			t.Errorf("density %d: %v vs %v", i, d[i], w)
		}
	}
	lo, hi, err := h.QuantileBins(0.5)
	if err != nil || !(lo < hi) {
		t.Fatalf("median bin %v %v %v", lo, hi, err)
	}
	if _, _, err := h.QuantileBins(0); !errors.Is(err, ErrNoValue) {
		t.Errorf("q=0 is under the first edge when values are below: %v", err)
	}
	if _, _, err := h.QuantileBins(2); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("q=2: %v", err)
	}
}

func TestHistogramMergeEqualsOnePass(t *testing.T) {
	xs := histData()
	for _, cut := range []int{1500, 0, len(xs), 1, len(xs) - 1} {
		whole, err1 := NewRunningHistogram(histEdges())
		if err1 != nil {
			t.Fatal(err1)
		}
		a, err2 := NewRunningHistogram(histEdges())
		if err2 != nil {
			t.Fatal(err2)
		}
		b, err3 := NewRunningHistogram(histEdges())
		if err3 != nil {
			t.Fatal(err3)
		}
		mustNil(t, whole.PushSlice(xs))
		mustNil(t, a.PushSlice(xs[:cut]))
		mustNil(t, b.PushSlice(xs[cut:]))
		mustNil(t, a.Merge(b))
		if !slices.Equal(a.Counts(), whole.Counts()) || a.Below() != whole.Below() || a.Above() != whole.Above() {
			t.Fatalf("cut %d", cut)
		}
	}
}

func TestHistogramSkipFormAndInvalid(t *testing.T) {
	xs := histData()
	dirty := append([]float64{math.NaN()}, xs...)
	dirty = append(dirty, math.Inf(1), math.Inf(-1))
	clean, err1 := NewRunningHistogram(histEdges())
	if err1 != nil {
		t.Fatal(err1)
	}
	skipping, err2 := NewRunningHistogram(histEdges())
	if err2 != nil {
		t.Fatal(err2)
	}
	mustNil(t, clean.PushSlice(xs))
	n, err := skipping.PushSliceSkipping(dirty)
	if err != nil || n != 3 || !slices.Equal(skipping.Counts(), clean.Counts()) || skipping.Count() != clean.Count() {
		t.Fatalf("skip form: %d %v", n, err)
	}
	if err := clean.PushSlice(dirty); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("strict: %v", err)
	}
	for _, e := range [][]float64{nil, {1}, {1, 1}, {2, 1}, {0, math.NaN()}, {0, math.Inf(1)}} {
		if h, err := NewRunningHistogram(e); !errors.Is(err, ErrInvalidInput) || h != nil {
			t.Errorf("edges %v: %v", e, err)
		}
	}
	other, err3 := NewRunningHistogram([]float64{0, 1, 2})
	if err3 != nil {
		t.Fatal(err3)
	}
	if err := clean.Merge(other); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("merge of different edges: %v", err)
	}
	empty, err4 := NewRunningHistogram(histEdges())
	if err4 != nil {
		t.Fatal(err4)
	}
	if _, err := empty.Density(); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("empty density: %v", err)
	}
	clean.Reset()
	if clean.Count() != 0 {
		t.Error("reset")
	}
}

func TestSkipFormsOfOlderRunningTypes(t *testing.T) {
	xs := []float64{1, 2.5, -3, 4, 8}
	dirty := []float64{1, math.NaN(), 2.5, -3, math.Inf(1), 4, 8, math.Inf(-1)}
	a, b := NewRunningMoments[float64](), NewRunningMoments[float64]()
	mustNil(t, a.PushSlice(xs))
	if n, err := b.PushSliceSkipping(dirty); err != nil || n != 3 || *a != *b {
		t.Errorf("moments: %d %v", n, err)
	}
	ws := []float64{1, 2, 3, 4, 5}
	dw := []float64{1, 7, 2, 3, 7, 4, 5, 7}
	wa, wb := NewRunningWeighted[float64](), NewRunningWeighted[float64]()
	for i, x := range xs {
		mustNil(t, wa.Push(x, ws[i]))
	}
	if n, err := wb.PushSliceSkipping(dirty, dw); err != nil || n != 3 || *wa != *wb {
		t.Errorf("weighted: %d %v", n, err)
	}
	if _, err := wb.PushSliceSkipping(xs, ws[:2]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("weighted length: %v", err)
	}
	ys := []float64{2, 1, 5, 3, 9}
	dy := []float64{2, 0, 1, 5, 0, 3, 9, math.NaN()}
	ca, cb := NewRunningCovariance[float64](), NewRunningCovariance[float64]()
	for i, x := range xs {
		mustNil(t, ca.Push(x, ys[i]))
	}
	if n, err := cb.PushSliceSkipping(dirty, dy); err != nil || n != 3 || *ca != *cb {
		t.Errorf("covariance: %d %v", n, err)
	}
	if _, err := cb.PushSliceSkipping(xs, ys[:2]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("covariance length: %v", err)
	}
	ea, err1 := NewExponentialMoments[float64](0.3)
	if err1 != nil {
		t.Fatal(err1)
	}
	eb, err2 := NewExponentialMoments[float64](0.3)
	if err2 != nil {
		t.Fatal(err2)
	}
	mustNil(t, func() error {
		for _, x := range xs {
			if err := ea.Push(x); err != nil {
				return err
			}
		}
		return nil
	}())
	if n, err := eb.PushSliceSkipping(dirty); err != nil || n != 3 || *ea != *eb {
		t.Errorf("exponential: %d %v", n, err)
	}
}

func TestFloat32SketchWorks(t *testing.T) {
	s, err := NewQuantileSketch[float32](0.05, 1, 100)
	mustNil(t, err)
	mustNil(t, s.PushSlice([]float32{1, 2, 3, 4, 5}))
	q, err := s.Quantile(0.5)
	if err != nil || !q.BoundHolds || math.Abs(float64(q.Value)-3) > 0.05*3*1.0001 {
		t.Fatalf("%v %v", q, err)
	}
}
