package stats

import (
	"errors"
	"math"
	"testing"
)

// Replay of tests/fixtures/variance_tests.tsv (read in place) with the tolerances of tests/variance_tests.rs.

func vtClose(t *testing.T, got float64, want string, tol float64) {
	t.Helper()
	w := num(want)
	if !(math.Abs(got-w) <= tol*math.Max(math.Abs(w), 0x1p-1022)) {
		t.Errorf("got %v want %v", got, w)
	}
}

func vtCentre(t *testing.T, name string) Centre[float64] {
	switch name {
	case "mean":
		return Centre[float64]{Kind: CentreMean}
	case "median":
		return Centre[float64]{Kind: CentreMedian}
	case "trim:1/4":
		return Centre[float64]{Kind: CentreTrimmed, Trim: 0.25}
	case "trim:1/10":
		return Centre[float64]{Kind: CentreTrimmed, Trim: 0.1}
	}
	t.Fatalf("centre %s", name)
	return Centre[float64]{}
}

func vtBartlettSummary(t *testing.T, g [][]float64, want string) {
	t.Helper()
	n := make([]int, 0, len(g))
	v := make([]float64, 0, len(g))
	for _, x := range g {
		n = append(n, len(x))
		var m float64
		for _, e := range x {
			m += e
		}
		m /= float64(len(x))
		var q float64
		for _, e := range x {
			q += (e - m) * (e - m)
		}
		v = append(v, q/float64(len(x)-1))
	}
	s, err := BartlettFromSummary(n, v)
	if err != nil {
		t.Fatal(err)
	}
	vtClose(t, s.Statistic, want, 1e-10)
}

func vtCheckLevene(t *testing.T, r []string, g [][]float64, cols []string, total int) {
	t.Helper()
	got, err := Levene(g, vtCentre(t, r[1]), make([]float64, total))
	if err != nil {
		t.Fatal(err)
	}
	vtClose(t, got.Statistic, cols[0], 1e-11)
	vtClose(t, got.DF1, cols[1], 0)
	vtClose(t, got.DF2, cols[2], 0)
	vtClose(t, got.P, cols[3], 1e-9)
	if r[1] == "median" {
		bf, err := BrownForsythe(g, make([]float64, total))
		if err != nil || bf != got {
			t.Errorf("brown_forsythe %+v vs %+v (%v)", bf, got, err)
		}
	}
}

func TestVarianceTestsOracleRows(t *testing.T) {
	var nl, nb, nf int
	for _, r := range fixtureRows(t, "variance_tests.tsv") {
		if r[0] == "kind" {
			continue
		}
		g := anovaGroups(r[2])
		cols := r[3:]
		total := 0
		for _, x := range g {
			total += len(x)
		}
		switch r[0] {
		case "levene":
			vtCheckLevene(t, r, g, cols, total)
			nl++
		case "bartlett":
			got, err := Bartlett(g)
			if err != nil {
				t.Fatal(err)
			}
			vtClose(t, got.Statistic, cols[0], 1e-11)
			vtClose(t, got.P, cols[3], 1e-9)
			vtBartlettSummary(t, g, cols[0])
			nb++
		case "ftest":
			got, err := FTestVariances(g[0], g[1])
			if err != nil {
				t.Fatal(err)
			}
			vtClose(t, got.Statistic, cols[0], 1e-11)
			vtClose(t, got.PLess, cols[3], 1e-9)
			vtClose(t, got.PGreater, cols[4], 1e-9)
			if math.Abs(got.PTwoSided-math.Min(2*math.Min(got.PLess, got.PGreater), 1)) > 1e-15 {
				t.Errorf("p_two_sided %v", got.PTwoSided)
			}
			nf++
		}
	}
	if nl < 30 || nb < 30 || nf < 4 {
		t.Fatalf("rows: %d %d %d", nl, nb, nf)
	}
}

func TestVarianceTestsInvalidInput(t *testing.T) {
	a, b := []float64{1, 2, 3}, []float64{4, 6, 9}
	mean := Centre[float64]{Kind: CentreMean}
	work := make([]float64, 6)
	if _, err := Levene([][]float64{a}, mean, work); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("one group: %v", err)
	}
	if _, err := Levene([][]float64{a, b}, mean, work[:5]); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short work: %v", err)
	}
	if _, err := Levene([][]float64{a, b}, Centre[float64]{Kind: CentreTrimmed, Trim: 0.5}, work); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("bad trim: %v", err)
	}
	if _, err := Bartlett([][]float64{a, {1}}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short group: %v", err)
	}
	flat := []float64{2, 2, 2}
	if _, err := Bartlett([][]float64{a, flat}); !errors.Is(err, ErrNoValue) {
		t.Errorf("flat: %v", err)
	}
	if _, err := FTestVariances(a, flat); !errors.Is(err, ErrNoValue) {
		t.Errorf("f flat: %v", err)
	}
	if _, err := FTestVariances(a, []float64{1, math.NaN()}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("f nan: %v", err)
	}
}
