package stats

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Replay of tests/data/ratio.tsv (read in place) with the tolerances of tests/ratio.rs.

func ratioVariances(s string) Variances {
	if s == "welch" {
		return VariancesWelch
	}
	return VariancesPooled
}

func ratioRun[T Float](f []string) (RatioResult[T], error) {
	conf := fromF64[T](num(f[4]))
	v := ratioVariances(f[3])
	switch f[0] {
	case "ratio_of_means_from_summary":
		a, b := strings.Split(f[1], ","), strings.Split(f[2], ",")
		p := func(s string) T { return fromF64[T](num(s)) }
		return RatioOfMeansFromSummary(p(a[0]), p(a[1]), int(num(a[2])), p(b[0]), p(b[1]), int(num(b[2])), v, conf)
	case "ratio_of_means_paired":
		return RatioOfMeansPaired(parseList[T](f[1]), parseList[T](f[2]), conf)
	}
	return RatioOfMeans(parseList[T](f[1]), parseList[T](f[2]), v, conf)
}

func ratioCheck[T Float](t *testing.T, f []string, tol float64, kinds map[string]int) {
	t.Helper()
	got, err := ratioRun[T](f)
	if err != nil {
		t.Fatalf("%v: %v", f[:5], err)
	}
	want := map[string]RatioKind{"bounded": RatioBounded, "outside": RatioOutside, "unlimited": RatioUnlimited}[f[5]]
	if got.Kind != want {
		t.Fatalf("%v: kind %v, want %s", f[:5], got.Kind, f[5])
	}
	kinds[f[5]]++
	if f[5] == "unlimited" {
		if got.HasLower() || got.HasUpper() {
			t.Errorf("%v: unlimited with a limit", f[:5])
		}
		return
	}
	scale := math.Max(math.Max(math.Abs(num(f[9])), math.Abs(num(f[10]))), math.Abs(float64(got.Ratio)))
	for i, g := range []T{got.Lower, got.Upper} {
		if w := num(f[9+i]); !(math.Abs(float64(g)-w) <= tol*scale) {
			t.Errorf("%v: limit %d got %v want %v", f[:5], i, g, w)
		}
	}
}

func TestRatioOracleRows(t *testing.T) {
	k64, k32 := map[string]int{}, map[string]int{}
	for _, f := range dataRows(t, "ratio.tsv") {
		ratioCheck[float64](t, f, 1e-9, k64)
		got, err1 := ratioRun[float64](f)
		if err1 != nil {
			t.Fatal(err1)
		}
		if w := num(f[6]); !(math.Abs(got.Ratio-w) <= 1e-12*math.Abs(w)) {
			t.Errorf("%v: ratio %v want %v", f[:5], got.Ratio, w)
		}
		if !strings.Contains(f[1]+f[2], "e+") {
			ratioCheck[float32](t, f, 2e-3, k32)
		}
	}
	for _, k := range []string{"bounded", "outside", "unlimited"} {
		if k64[k] <= 10 {
			t.Errorf("kind %s has %d rows", k, k64[k])
		}
	}
}

func TestRatioAbsentLimitIsNotANumber(t *testing.T) {
	// Mean of y near zero with noisy data: the set is not a bounded interval.
	x := []float64{10, 11, 9, 10.5, 9.5}
	y := []float64{0.5, -0.6, 0.4, -0.5, 0.1}
	r, err := RatioOfMeans(x, y, VariancesPooled, 0.95)
	if err != nil {
		t.Fatal(err)
	}
	if r.Kind == RatioBounded {
		t.Fatalf("kind %v, want not bounded", r.Kind)
	}
	if r.Kind == RatioUnlimited && (r.HasLower() || r.HasUpper()) {
		t.Error("unlimited must carry no limit")
	}
	if r.Kind == RatioOutside && (!r.HasLower() || !r.HasUpper()) {
		t.Error("outside carries both ends")
	}
	// Half-lines: one limit exists, the other is NaN.
	for _, c := range []struct {
		k          RatioKind
		lo, hi     bool
		mx, sx, sy float64
	}{{RatioAtLeast, true, false, 4, 1, 1}, {RatioAtMost, false, true, -4, 1, 1}} {
		tq := studentQuantile(5.0, 0.9)
		res, err := ratioFieller(ratioParts[float64]{mx: c.mx, my: tq, sx: c.sx, sy: c.sy, df: 5}, 0.9)
		if err != nil || res.Kind != c.k || res.HasLower() != c.lo || res.HasUpper() != c.hi {
			t.Errorf("half line %v: %+v %v", c.k, res, err)
		}
	}
}

func TestRatioErrorsAndForms(t *testing.T) {
	if _, err := RatioOfMeansFromSummary(1.0, 1, 5, 0, 1, 5, VariancesWelch, 0.95); !errors.Is(err, ErrNoValue) {
		t.Errorf("zero mean of y: %v", err)
	}
	if _, err := RatioOfMeans([]float64{1}, []float64{1, 2}, VariancesPooled, 0.95); err == nil {
		t.Error("one value must fail")
	}
	if _, err := RatioOfMeansPaired([]float64{1, 2, 3}, []float64{1, 2}, 0.95); err == nil {
		t.Error("length mismatch must fail")
	}
	x := []float64{12, 13.5, 11.8, 12.9, 13.1}
	y := []float64{6.1, 5.8, 6.4, 6.0, 5.7}
	r1, e1 := RatioOfMeans(x, y, VariancesPooled, 0.95)
	r2, e2 := RatioOfMeansPaired(x, y, 0.95)
	if e1 != nil || e2 != nil || r1.Kind != RatioBounded || r2.Kind != RatioBounded || !(r1.Lower <= r1.Ratio && r1.Ratio <= r1.Upper) {
		t.Errorf("forms: %+v %+v", r1, r2)
	}
}
