package stats

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func sClose(a, b, tol, floor float64) bool {
	return math.Abs(a-b) <= tol*math.Max(math.Abs(b), floor)
}

func sRows(t *testing.T, kind string) [][]string {
	var out [][]string
	for _, r := range dataRows(t, "streaming.tsv") {
		if r[0] == kind {
			out = append(out, r)
		}
	}
	return out
}

func TestStreamingMomentsReplay(t *testing.T) {
	rows := sRows(t, "moments")
	if len(rows) != 60 && len(rows) != 0 {
		t.Fatalf("rows %d", len(rows))
	}
	for _, r := range rows {
		xs := parseList[float64](r[2])
		tol, tolR := 1e-12, 1e-12
		if math.Abs(xs[0]) > 1e8 {
			tolR = 1e-9
		}
		a, b := NewRunningMoments[float64](), NewRunningMoments[float64]()
		whole := NewRunningMoments[float64]()
		for i, x := range xs {
			if err := whole.Push(x); err != nil {
				t.Fatal(err)
			}
			if i < len(xs)/2 {
				if err := a.Push(x); err != nil {
					t.Fatal(err)
				}
			} else {
				if err := b.Push(x); err != nil {
					t.Fatal(err)
				}
			}
		}
		if err := a.Merge(b); err != nil {
			t.Fatal(err)
		}
		for tag, m := range map[string]*RunningMoments[float64]{"push": whole, "merge": a} {
			tl := tol
			if tag == "merge" {
				tl = 1e-13
				if tolR > 1e-12 {
					tolR = 1e-9
				}
			}
			checkMomentsRow(t, r, tag, m, math.Max(tolR, tl))
		}
	}
}

func checkMomentsRow(t *testing.T, r []string, tag string, m *RunningMoments[float64], tolR float64) {
	t.Helper()
	n, meanO, m2, m3, m4 := num(r[3]), num(r[4]), num(r[5]), num(r[6]), num(r[7])
	if float64(m.Count()) != n {
		t.Fatalf("%s %s count", r[1], tag)
	}
	if v, e := m.Mean(); e != nil {
		t.Fatal(e)
	} else if !sClose(v, meanO, 1e-12, 0) {
		t.Errorf("%s %s mean %v %v", r[1], tag, v, meanO)
	}
	if v, e := m.VariancePopulation(); e != nil {
		t.Fatal(e)
	} else if !sClose(v, m2/n, 1e-12, 0) {
		t.Errorf("%s %s varp", r[1], tag)
	}
	if n >= 2 {
		if v, e := m.Variance(); e != nil {
			t.Fatal(e)
		} else if !sClose(v, m2/(n-1), 1e-12, 0) {
			t.Errorf("%s %s var", r[1], tag)
		}
	}
	checkMomentsSpread(t, r[1], tag, m, n, m2)
	if m2 > 0 {
		p2, p3, p4 := m2/n, m3/n, m4/n
		g1, g2 := p3/(p2*math.Sqrt(p2)), p4/p2/p2-3
		if s, e := m.Skewness(BiasBiased); e != nil {
			t.Fatal(e)
		} else if !sClose(s, g1, tolR, 1) {
			t.Errorf("%s %s skew %v %v", r[1], tag, s, g1)
		}
		if k, e := m.Kurtosis(BiasBiased); e != nil {
			t.Fatal(e)
		} else if !sClose(k, g2, tolR, 1) {
			t.Errorf("%s %s kurt %v %v", r[1], tag, k, g2)
		}
	}
	if v, e := m.Min(); e != nil {
		t.Fatal(e)
	} else if v != num(r[8]) {
		t.Errorf("%s min", r[1])
	}
	if v, e := m.Max(); e != nil {
		t.Fatal(e)
	} else if v != num(r[9]) {
		t.Errorf("%s max", r[1])
	}
}

func checkMomentsSpread(t *testing.T, row, tag string, m *RunningMoments[float64], n, m2 float64) {
	t.Helper()
	if n >= 2 {
		for name, method := range map[string]func() (float64, error){
			"sd": m.StandardDeviation, "se": m.StandardError,
		} {
			want := math.Sqrt(m2 / (n - 1))
			if name == "se" {
				want = math.Sqrt(m2 / (n - 1) / n)
			}
			if got, err := method(); err != nil || !sClose(got, want, 1e-12, 0) {
				t.Errorf("%s %s %s: %v want %v (%v)", row, tag, name, got, want, err)
			}
		}
	}
}

func TestStreamingMomentsMatchBatch(t *testing.T) {
	data := []float64{1, 2, 4, 8}
	for n := 0; n <= 4; n++ {
		m := NewRunningMoments[float64]()
		if err := m.PushSlice(data[:n]); err != nil {
			t.Fatal(err)
		}
		mv, merr := m.Mean()
		bv, berr := Mean(data[:n])
		if (merr == nil) != (berr == nil) || (merr == nil && !sClose(mv, bv, 1e-13, 0)) {
			t.Errorf("mean %d", n)
		}
		for _, bias := range []Bias{BiasBiased, BiasCorrected} {
			sv, serr := m.Skewness(bias)
			bs, berr := Skewness(data[:n], bias)
			if (serr == nil) != (berr == nil) || (serr == nil && !sClose(sv, bs, 1e-13, 1)) {
				t.Errorf("skew %d %v", n, bias)
			}
			kv, kerr := m.Kurtosis(bias)
			bk, berr := Kurtosis(data[:n], bias)
			if (kerr == nil) != (berr == nil) || (kerr == nil && !sClose(kv, bk, 1e-13, 1)) {
				t.Errorf("kurt %d %v", n, bias)
			}
		}
	}
}

func TestStreamingMomentsFloat32(t *testing.T) {
	m := NewRunningMoments[float32]()
	for _, x := range []float32{1, 2, 4} {
		if err := m.Push(x); err != nil {
			t.Fatal(err)
		}
	}
	if v, e := m.Mean(); e != nil {
		t.Fatal(e)
	} else if !sClose(float64(v), 7.0/3, 1e-6, 0) {
		t.Errorf("mean %v", v)
	}
}

func TestStreamingMomentsInvalid(t *testing.T) {
	m := NewRunningMoments[float64]()
	if err := m.Push(1); err != nil {
		t.Fatal(err)
	}
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		var e *InvalidInputError
		if err := m.Push(bad); !errors.As(err, &e) || e.Name != "x" {
			t.Errorf("push %v", err)
		}
		if err := m.PushSlice([]float64{2, bad}); !errors.Is(err, ErrInvalidInput) {
			t.Errorf("slice %v", err)
		}
	}
	if m.Count() != 1 {
		t.Error("state changed")
	}
	if _, err := NewRunningMoments[float64]().Mean(); !errors.Is(err, ErrInvalidInput) {
		t.Error("empty mean")
	}
	c := NewRunningMoments[float64]()
	if err := c.PushSlice([]float64{5, 5, 5, 5}); err != nil {
		t.Fatal(err)
	}
	if _, err := c.Skewness(BiasBiased); !errors.Is(err, ErrNoValue) {
		t.Error("zero spread")
	}
	m.Reset()
	if m.Count() != 0 {
		t.Error("reset")
	}
}

func TestStreamingWeightedReplay(t *testing.T) {
	for _, r := range sRows(t, "weighted") {
		xs, ws := parseList[float64](r[2]), parseList[float64](r[3])
		sw, meanO, m2 := num(r[4]), num(r[5]), num(r[6])
		w, a, b := NewRunningWeighted[float64](), NewRunningWeighted[float64](), NewRunningWeighted[float64]()
		for i := range xs {
			if err := w.Push(xs[i], ws[i]); err != nil {
				t.Fatal(err)
			}
			if i < len(xs)/2 {
				if err := a.Push(xs[i], ws[i]); err != nil {
					t.Fatal(err)
				}
			} else {
				if err := b.Push(xs[i], ws[i]); err != nil {
					t.Fatal(err)
				}
			}
		}
		if err := a.Merge(b); err != nil {
			t.Fatal(err)
		}
		if !sClose(w.SumOfWeights(), sw, 1e-13, 0) {
			t.Errorf("%s sw", r[1])
		}
		batch, err1 := WeightedVariance(xs, ws)
		if err1 != nil {
			t.Fatal(err1)
		}
		for tag, s := range map[string]*RunningWeighted[float64]{"push": w, "merge": a} {
			if v, e := s.Mean(); e != nil {
				t.Fatal(e)
			} else if !sClose(v, meanO, 1e-13, 0) {
				t.Errorf("%s %s mean", r[1], tag)
			}
			if v, e := s.Variance(); e != nil {
				t.Fatal(e)
			} else if !sClose(v, m2/sw, 1e-12, 0) || !sClose(v, batch, 1e-12, 0) {
				t.Errorf("%s %s var", r[1], tag)
			}
		}
	}
}

func TestStreamingWeightedInvalid(t *testing.T) {
	w := NewRunningWeighted[float64]()
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
		var e *InvalidInputError
		if err := w.Push(1, bad); !errors.As(err, &e) || e.Name != "w" {
			t.Errorf("w %v", bad)
		}
	}
	if err := w.Push(math.NaN(), 1); !errors.Is(err, ErrInvalidInput) {
		t.Error("x")
	}
}

func TestStreamingCovarianceReplay(t *testing.T) {
	for _, r := range sRows(t, "cov") {
		xs, ys := parseList[float64](r[2]), parseList[float64](r[3])
		mx, my, sxx, syy, sxy := num(r[4]), num(r[5]), num(r[6]), num(r[7]), num(r[8])
		n := float64(len(xs))
		whole, a, b := NewRunningCovariance[float64](), NewRunningCovariance[float64](), NewRunningCovariance[float64]()
		for i := range xs {
			if err := whole.Push(xs[i], ys[i]); err != nil {
				t.Fatal(err)
			}
			if i < len(xs)/2 {
				if err := a.Push(xs[i], ys[i]); err != nil {
					t.Fatal(err)
				}
			} else {
				if err := b.Push(xs[i], ys[i]); err != nil {
					t.Fatal(err)
				}
			}
		}
		if err := a.Merge(b); err != nil {
			t.Fatal(err)
		}
		for tag, c := range map[string]*RunningCovariance[float64]{"push": whole, "merge": a} {
			if v, e := c.Covariance(); e != nil {
				t.Fatal(e)
			} else if !sClose(v, sxy/(n-1), 1e-12, 0) {
				t.Errorf("%s %s cov", r[1], tag)
			}
			if v, e := c.Correlation(); e != nil {
				t.Fatal(e)
			} else if !sClose(v, sxy/(math.Sqrt(sxx)*math.Sqrt(syy)), 1e-12, 0) {
				t.Errorf("%s %s corr", r[1], tag)
			}
			if v, e := c.Slope(); e != nil {
				t.Fatal(e)
			} else if !sClose(v, sxy/sxx, 1e-12, 0) {
				t.Errorf("%s %s slope", r[1], tag)
			}
			if v, e := c.Intercept(); e != nil {
				t.Fatal(e)
			} else if !sClose(v, my-sxy/sxx*mx, 1e-10, 1) {
				t.Errorf("%s %s intercept", r[1], tag)
			}
		}
	}
}

func TestStreamingCovarianceInvalid(t *testing.T) {
	c := NewRunningCovariance[float64]()
	var e *InvalidInputError
	if err := c.Push(1, math.NaN()); !errors.As(err, &e) || e.Name != "y" {
		t.Error("y")
	}
	if err := c.Push(math.NaN(), 1); !errors.As(err, &e) || e.Name != "x" {
		t.Error("x")
	}
	if err := c.Push(1, 2); err != nil {
		t.Fatal(err)
	}
	if err := c.Push(1, 3); err != nil {
		t.Fatal(err)
	}
	if _, err := c.Slope(); !errors.Is(err, ErrNoValue) {
		t.Error("slope")
	}
	if _, err := c.Correlation(); !errors.Is(err, ErrNoValue) {
		t.Error("corr")
	}
}

func TestStreamingExponentialReplay(t *testing.T) {
	for _, r := range sRows(t, "ewm") {
		e, err := NewExponentialMoments(num(r[2]))
		if err != nil {
			t.Fatal(err)
		}
		for _, x := range parseList[float64](r[3]) {
			if err := e.Push(x); err != nil {
				t.Fatal(err)
			}
		}
		if v, e := e.Mean(); e != nil {
			t.Fatal(e)
		} else if !sClose(v, num(r[4]), 1e-13, 1) {
			t.Errorf("%s mean", r[1])
		}
		want := num(r[5])
		if v, e := e.Variance(); e != nil {
			t.Fatal(e)
		} else if math.Abs(v-want) > 1e-12*math.Max(want, 1e-3) {
			t.Errorf("%s var", r[1])
		}
	}
}

func TestStreamingExponentialInvalid(t *testing.T) {
	for _, bad := range []float64{0, -0.5, 1.5, math.NaN(), math.Inf(1)} {
		var e *InvalidInputError
		if _, err := NewExponentialMoments(bad); !errors.As(err, &e) || e.Name != "alpha" {
			t.Errorf("alpha %v", bad)
		}
	}
	e, err1 := NewExponentialMoments(0.5)
	if err1 != nil {
		t.Fatal(err1)
	}
	if _, err := e.Mean(); !errors.Is(err, ErrInvalidInput) {
		t.Error("empty")
	}
	if err := e.Push(math.NaN()); !errors.Is(err, ErrInvalidInput) {
		t.Error("nan")
	}
}

func TestStreamingFloat32CountLimit(t *testing.T) {
	a := NewRunningMoments[float32]()
	if err := a.Push(1); err != nil {
		t.Fatal(err)
	}
	for i := 0; i < 23; i++ {
		c := *a
		if err := a.Merge(&c); err != nil {
			t.Fatal(err)
		}
	}
	c := *a
	var e *InvalidInputError
	if err := a.Merge(&c); !errors.As(err, &e) || e.Name != "data" || a.Count() != 1<<23 {
		t.Errorf("limit %v", err)
	}
}

func TestStreamingDocsHoldTheExample(t *testing.T) {
	doc := string(repoFile(t, "docs/go.md"))
	for _, want := range []string{"stats.NewRunningMoments[float64]()", "3 2.3333 2.3333 <nil>"} {
		if !strings.Contains(doc, want) {
			t.Errorf("docs/go.md lacks %q", want)
		}
	}
}
