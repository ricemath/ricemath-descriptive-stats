package stats

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func adjustMethod(t *testing.T, name string) AdjustMethod {
	t.Helper()
	m, ok := map[string]AdjustMethod{
		"bonferroni": AdjustBonferroni, "sidak": AdjustSidak, "holm": AdjustHolm,
		"holm_sidak": AdjustHolmSidak, "hochberg": AdjustHochberg,
		"bh": AdjustBenjaminiHochberg, "by": AdjustBenjaminiYekutieli,
	}[name]
	if !ok {
		t.Fatalf("unknown method %s", name)
	}
	return m
}

func pList(s string) []float64 {
	out := make([]float64, 0, len(s))
	for _, v := range strings.Fields(s) {
		out = append(out, num(v))
	}
	return out
}

func TestPAdjustReplay(t *testing.T) {
	var lists [][]float64
	checked := 0
	for _, f := range fixtureRows(t, "p_adjust_cases.tsv") {
		switch f[0] {
		case "P":
			lists = append(lists, pList(f[2]))
		case "R":
			id, err1 := strconv.Atoi(f[1])
			if err1 != nil {
				t.Fatal(err1)
			}
			p, method, alpha := lists[id], adjustMethod(t, f[2]), num(f[3])
			adj, err := PAdjust(p, method)
			if err != nil {
				t.Fatal(err)
			}
			flags, count, err := Reject(p, alpha, method)
			if err != nil {
				t.Fatal(err)
			}
			n := 0
			for i, c := range f[4] {
				want := c == '1'
				if (adj[i] <= alpha) != want || flags[i] != want {
					t.Fatalf("list %d method %s alpha %g position %d", id, f[2], alpha, i)
				}
				if want {
					n++
				}
			}
			if count != n || len(f[4]) != len(p) {
				t.Fatalf("count %d vs %d", count, n)
			}
			checked++
		case "H":
			got, err := PAdjust([]float64{0.01, 0.04, 0.03, 0.005}, adjustMethod(t, f[1]))
			if err != nil {
				t.Fatal(err)
			}
			for i, w := range pList(f[2]) {
				if math.Abs(got[i]-w) > 1e-12 {
					t.Errorf("%s: %v vs %v", f[1], got[i], w)
				}
			}
		}
	}
	if checked <= 6000 {
		t.Fatalf("checked %d", checked)
	}
}

func TestPAdjustTiesF32AndInvalid(t *testing.T) {
	out, err := PAdjust([]float32{0.2, 0.01, 0.2, 0.01}, AdjustBenjaminiYekutieli)
	if err != nil || out[0] != out[2] || out[1] != out[3] {
		t.Fatal(out, err)
	}
	for _, p := range [][]float64{{}, {math.NaN(), 0.2}, {-0.1, 0.2}, {1.5, 0.2}} {
		var e *InvalidInputError
		if _, err := PAdjust(p, AdjustHolm); !errors.As(err, &e) || e.Name != "p" {
			t.Errorf("%v: %v", p, err)
		}
	}
	var e *InvalidInputError
	if _, _, err := Reject([]float64{0.1}, 0, AdjustHolm); !errors.As(err, &e) || e.Name != "alpha" {
		t.Errorf("alpha: %v", err)
	}
}
