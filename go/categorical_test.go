package stats

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// fixtureRows reads a file of tests/fixtures in place, without comment lines.
func fixtureRows(t *testing.T, name string) [][]string {
	t.Helper()
	var rows [][]string
	for _, l := range strings.Split(string(repoFile(t, "tests/fixtures/"+name)), "\n") {
		if l != "" && !strings.HasPrefix(l, "#") {
			rows = append(rows, strings.Split(l, "\t"))
		}
	}
	return rows
}

func countList(t *testing.T, s string) []uint64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]uint64, 0, len(parts))
	for _, v := range parts {
		n, err := strconv.ParseUint(v, 10, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, n)
	}
	return out
}

func closeStat(t *testing.T, got, want float64, what string) {
	t.Helper()
	if math.Abs(got-want) > 1e-12*math.Max(math.Abs(want), 1e-300) {
		t.Errorf("%s: %v vs %v", what, got, want)
	}
}

func closeP(t *testing.T, got, want float64, what string) {
	t.Helper()
	if math.Abs(got-want) > 1e-10*math.Abs(want)+1e-300 {
		t.Errorf("%s: %v vs %v", what, got, want)
	}
}

func tableArgs(t *testing.T, a string) (int, int, []uint64) {
	v := countList(t, a)
	return int(v[0] & 0xffff), int(v[1] & 0xffff), v[2:]
}

func gofArgs(t *testing.T, a string) (int, []uint64, []float64) {
	p := strings.Split(a, ";")
	par, _ := strconv.Atoi(p[0])
	parts := strings.Split(p[2], ",")
	e := make([]float64, 0, len(parts))
	for _, s := range parts {
		e = append(e, num(s))
	}
	return par, countList(t, p[1]), e
}

func TestCategoricalReplay(t *testing.T) {
	seen := map[string]int{}
	for _, r := range fixtureRows(t, "categorical.tsv") {
		if r[0] == "kind" {
			continue
		}
		seen[r[0]]++
		want := [4]float64{num(r[2]), num(r[3]), num(r[4]), num(r[5])}
		switch r[0] {
		case "indep":
			nr, nc, rest := tableArgs(t, r[1])
			got, err := ChiSquareIndependence[float64](rest[:len(rest)-1], nr, nc, rest[len(rest)-1] == 1)
			if err != nil {
				t.Fatal(err)
			}
			closeStat(t, got.Statistic, want[0], r[1])
			if got.DF != want[1] {
				t.Errorf("%s df %v", r[1], got.DF)
			}
			closeP(t, got.PValue, want[2], r[1])
			closeStat(t, got.MinExpected, want[3], r[1])
		case "gindep":
			nr, nc, tb := tableArgs(t, r[1])
			got, err := GTestIndependence[float64](tb, nr, nc)
			if err != nil {
				t.Fatal(err)
			}
			closeStat(t, got.Statistic, want[0], r[1])
			closeP(t, got.PValue, want[2], r[1])
		case "cramer":
			nr, nc, tb := tableArgs(t, r[1])
			got, err := CramersV[float64](tb, nr, nc)
			if err != nil {
				t.Fatal(err)
			}
			closeStat(t, got, want[0], r[1])
		default:
			replayOther(t, r, want)
		}
	}
	for kind, min := range map[string]int{"indep": 40, "gindep": 40, "cramer": 40, "phi": 7, "gof": 8, "ggof": 8, "mcnemar": 28} {
		if seen[kind] < min {
			t.Errorf("kind %s: %d rows", kind, seen[kind])
		}
	}
}

func replayOther(t *testing.T, r []string, want [4]float64) {
	t.Helper()
	{
		{
			switch r[0] {
			case "phi":
				c := countList(t, r[1])
				got, err := PhiCoefficient[float64](c[0], c[1], c[2], c[3])
				if err != nil {
					t.Fatal(err)
				}
				closeStat(t, got, want[0], r[1])
			case "gof":
				par, o, e := gofArgs(t, r[1])
				got, err := ChiSquareGof(o, e, par)
				if err != nil {
					t.Fatal(err)
				}
				closeStat(t, got.Statistic, want[0], r[1])
				if got.DF != want[1] {
					t.Errorf("%s df %v", r[1], got.DF)
				}
				closeP(t, got.PValue, want[2], r[1])
				closeStat(t, got.MinExpected, want[3], r[1])
			case "ggof":
				par, o, e := gofArgs(t, r[1])
				got, err := GTestGof(o, e, par)
				if err != nil {
					t.Fatal(err)
				}
				closeStat(t, got.Statistic, want[0], r[1])
				closeP(t, got.PValue, want[2], r[1])
			case "mcnemar":
				a := countList(t, r[1])
				got, err := McNemar[float64](a[0], a[1], a[2] == 1)
				if err != nil {
					t.Fatal(err)
				}
				closeStat(t, got.Statistic, want[0], r[1])
				tol := 1e-12
				if a[0]+a[1] > 1000 {
					tol = 1e-10
				}
				if math.Abs(got.PValue-want[2]) > tol*want[2]+1e-300 {
					t.Errorf("%s: %v vs %v", r[1], got.PValue, want[2])
				}
			default:
				t.Fatalf("unknown kind %s", r[0])
			}
		}
	}
}

func TestCategoricalHandCaseAndExpected(t *testing.T) {
	r, err := ChiSquareIndependence[float64]([]uint64{10, 20, 30, 40}, 2, 2, false)
	if err != nil || math.Abs(r.Statistic-50.0/63.0) > 1e-15 || r.DF != 1 || r.MinExpected != 12 {
		t.Fatal(r, err)
	}
	e, err := ExpectedCounts[float64]([]uint64{10, 20, 30, 40}, 2, 2)
	if err != nil || len(e) != 4 || e[0] != 12 || e[1] != 18 || e[2] != 28 || e[3] != 42 {
		t.Fatal(e, err)
	}
	z, _ := ChiSquareIndependence[float64]([]uint64{2, 4, 6, 4, 8, 12}, 2, 3, false)
	if z.Statistic != 0 || z.PValue != 1 {
		t.Fatal(z)
	}
	for n := uint64(1); n <= 60; n++ {
		p, _ := McNemar[float64](0, n, true)
		want := math.Pow(0.5, float64(n)-1)
		if p.PValue != want {
			t.Errorf("n=%d: %v", n, p.PValue)
		}
	}
	f32, err := ChiSquareIndependence[float32]([]uint64{10, 20, 30, 40}, 2, 2, false)
	if err != nil || math.Abs(float64(f32.Statistic)-50.0/63.0) > 1e-6 {
		t.Fatal(f32, err)
	}
}

func TestCategoricalInvalidInputs(t *testing.T) {
	bad := func(err error, name string) {
		t.Helper()
		var e *InvalidInputError
		if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &e) || e.Name != name {
			t.Errorf("want invalid %s, got %v", name, err)
		}
	}
	_, err := ChiSquareGof([]uint64{5, 5}, []float64{0, 10}, 0)
	bad(err, "expected")
	_, err = ChiSquareGof([]uint64{5, 5, 5}, []float64{5, 5, 5}, 2)
	bad(err, "estimated_parameters")
	_, err = ChiSquareGofUniform[float64]([]uint64{0, 0})
	bad(err, "observed")
	_, err = ChiSquareIndependence[float64]([]uint64{1, 2, 3}, 2, 2, false)
	bad(err, "table")
	_, err = ChiSquareIndependence[float64]([]uint64{1, 2, 3, 4, 5, 6}, 2, 3, true)
	bad(err, "yates")
	_, err = GTestIndependence[float64]([]uint64{0, 0, 0, 0}, 2, 2)
	bad(err, "table")
	_, err = McNemar[float64](0, 0, true)
	bad(err, "b")
	if _, err = PhiCoefficient[float64](0, 0, 3, 4); !errors.Is(err, ErrNoValue) {
		t.Errorf("phi: %v", err)
	}
}
