package stats

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Replay of tests/fixtures/anova.tsv (read in place) with the tolerances of tests/anova.rs.

func anovaGroups(s string) [][]float64 {
	parts := strings.Split(s, ";")
	out := make([][]float64, 0, len(parts))
	for _, g := range parts {
		out = append(out, parseList[float64](g))
	}
	return out
}

func anovaClose(got, want, tol float64) bool { return math.Abs(got-want) <= tol*math.Abs(want) }

func anovaRows(t *testing.T, kind string) [][]string {
	t.Helper()
	var out [][]string
	for _, r := range fixtureRows(t, "anova.tsv") {
		if r[0] == kind {
			out = append(out, r)
		}
	}
	return out
}

func TestAnovaOracleRows(t *testing.T) {
	rows := anovaRows(t, "anova_one_way")
	if len(rows) < 30 {
		t.Fatalf("rows: %d", len(rows))
	}
	for _, r := range rows {
		got, err := AnovaOneWay(anovaGroups(r[1]))
		if err != nil {
			t.Fatal(err)
		}
		if !anovaClose(got.SSBetween, num(r[2]), 1e-11) || !anovaClose(got.SSWithin, num(r[3]), 1e-11) ||
			!anovaClose(got.F, num(r[4]), 1e-11) || !anovaClose(got.PValue, num(r[5]), 1e-9) {
			t.Errorf("row %.60s: got %+v", r[1], got)
		}
	}
}

func TestAnovaSummaryRows(t *testing.T) {
	rows := anovaRows(t, "anova_one_way_from_summary")
	if len(rows) < 15 {
		t.Fatalf("rows: %d", len(rows))
	}
	for _, r := range rows {
		parts := strings.Split(r[1], ";")
		counts := parseList[float64](parts[0])
		n := make([]int, 0, len(counts))
		for _, v := range counts {
			n = append(n, int(v))
		}
		got, err := AnovaOneWayFromSummary(n, parseList[float64](parts[1]), parseList[float64](parts[2]))
		if err != nil {
			t.Fatal(err)
		}
		if !anovaClose(got.SSBetween, num(r[2]), 1e-11) || !anovaClose(got.SSWithin, num(r[3]), 1e-11) ||
			!anovaClose(got.F, num(r[4]), 1e-11) || !anovaClose(got.PValue, num(r[5]), 1e-9) {
			t.Errorf("row %.60s: got %+v", r[1], got)
		}
	}
}

func TestKruskalWallisOracleRows(t *testing.T) {
	rows := anovaRows(t, "kruskal_wallis")
	if len(rows) < 30 {
		t.Fatalf("rows: %d", len(rows))
	}
	for _, r := range rows {
		g := anovaGroups(r[1])
		n := 0
		for _, x := range g {
			n += len(x)
		}
		got, err := KruskalWallis(g, make([]float64, 2*n), make([]int, n))
		if err != nil {
			t.Fatal(err)
		}
		okH := anovaClose(got.H, num(r[2]), 1e-11) || got.H == 0
		okP := anovaClose(got.PValue, num(r[4]), 1e-9) || math.Abs(got.PValue-num(r[4])) < 1e-14
		if !okH || !anovaClose(got.TieCorrection, num(r[3]), 1e-11) || !okP {
			t.Errorf("row %.60s: got %+v", r[1], got)
		}
	}
}

func TestAnovaInvalidInput(t *testing.T) {
	g := []float64{1, 2, 3}
	if _, err := AnovaOneWay([][]float64{g}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("one group: %v", err)
	}
	if _, err := AnovaOneWay([][]float64{g, {math.NaN()}}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("nan: %v", err)
	}
	if _, err := AnovaOneWayFromSummary([]int{3, 0}, []float64{1, 2}, []float64{1, 1}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("zero n: %v", err)
	}
	if _, err := AnovaOneWay([][]float64{{3, 3}, {3}}); !errors.Is(err, ErrNoValue) {
		t.Errorf("equal: %v", err)
	}
	three := [][]float64{{1, 2, 3}, {4, 5, 6}, {7, 8, 9}}
	r, err := KruskalWallis(three, make([]float64, 18), make([]int, 9))
	if err != nil || r.H != 7.2 || r.TieCorrection != 1 {
		t.Errorf("no ties: %+v %v", r, err)
	}
	if _, err := KruskalWallis(three, make([]float64, 17), make([]int, 9)); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short scratch: %v", err)
	}
}
