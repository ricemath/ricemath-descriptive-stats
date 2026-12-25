package stats

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// censoredRows reads the reference rows of tests/fixtures/censored.tsv in place.
func censoredRows(t *testing.T, kind string) [][]string {
	t.Helper()
	raw, err := os.ReadFile("../tests/fixtures/censored.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(string(raw), "\n") {
		f := strings.Split(line, "\t")
		if len(f) == 7 && f[0] == kind {
			rows = append(rows, f)
		}
	}
	return rows
}

func closeRel(t *testing.T, name string, got, want, tol float64) {
	t.Helper()
	if math.Abs(got-want) > tol*math.Max(1, math.Abs(want)) {
		t.Errorf("%s: got %v want %v", name, got, want)
	}
}

func parseData(t *testing.T, s string) ([]float64, []bool) {
	t.Helper()
	v := make([]float64, 0, 16)
	d := make([]bool, 0, 16)
	for _, p := range strings.Split(s, ",") {
		a, b, _ := strings.Cut(p, ":")
		x, err := strconv.ParseFloat(a, 64)
		if err != nil {
			t.Fatal(err)
		}
		v, d = append(v, x), append(d, b == "1")
	}
	return v, d
}

func TestKaplanMeierReplay(t *testing.T) {
	cases := map[string]map[string]float64{}
	opts, data := map[string]string{}, map[string]string{}
	for _, f := range censoredRows(t, "km") {
		if cases[f[1]] == nil {
			cases[f[1]] = map[string]float64{}
		}
		cases[f[1]][f[5]] = num(f[6])
		opts[f[1]], data[f[1]] = f[2], f[3]
	}
	if len(cases) == 0 {
		t.Fatal("no km rows")
	}
	for name, want := range cases {
		values, detected := parseData(t, data[name])
		c := CensoringRight
		if opts[name] == "left" {
			c = CensoringLeft
		}
		n := len(values)
		ov, of, ovar := make([]float64, n), make([]float64, n), make([]float64, n)
		r, err := KaplanMeier(values, detected, c, make([]int, n), ov, of, ovar)
		if err != nil {
			t.Fatalf("%s: %v", name, err)
		}
		for j := 0; j < r.Steps; j++ {
			k := strconv.Itoa(j)
			closeRel(t, name+" value", ov[j], want["value["+k+"]"], 1e-13)
			closeRel(t, name+" cdf", of[j], want["cdf["+k+"]"], 1e-13)
			closeRel(t, name+" var", ovar[j], want["var["+k+"]"], 1e-13)
		}
		closeRel(t, name+" below", r.BelowFirst, want["below"], 1e-13)
		closeRel(t, name+" below_var", r.BelowFirstVariance, want["below_var"], 1e-13)
		m, err := KaplanMeierMean(values, detected, c, make([]int, n))
		if err != nil {
			t.Fatalf("%s mean: %v", name, err)
		}
		closeRel(t, name+" mean", m.Mean, want["mean"], 1e-13)
		closeRel(t, name+" mean_var", m.Variance, want["mean_var"], 1e-13)
		if m.Restricted != (want["restricted"] == 1) {
			t.Errorf("%s restricted", name)
		}
		// the step function reads back the estimate and its quantile
		got, err := KaplanMeierAt(ov[r.Steps-1], ov[:r.Steps], of[:r.Steps], r.BelowFirst)
		if err != nil || got != of[r.Steps-1] {
			t.Errorf("%s at: %v %v", name, got, err)
		}
	}
}

func TestKaplanMeierIntervalReplay(t *testing.T) {
	rows := censoredRows(t, "iv")
	if len(rows) == 0 {
		t.Fatal("no iv rows")
	}
	for _, f := range rows {
		side, lvl, _ := strings.Cut(f[2], "|")
		c := CensoringRight
		if side == "left" {
			c = CensoringLeft
		}
		iv, err := KaplanMeierInterval(num(f[3]), num(f[4]), c, num(lvl))
		if err != nil {
			t.Fatal(err)
		}
		got := iv.High
		if f[5] == "low" {
			got = iv.Low
		}
		closeRel(t, f[1]+f[2]+f[5], got, num(f[6]), 1e-12)
	}
}

func TestKaplanMeierStepsAndErrors(t *testing.T) {
	v, c := []float64{1, 2, 3}, []float64{1.0 / 5.0, 2.0 / 5.0, 7.0 / 10.0}
	if q, err := KaplanMeierQuantile(1.0/2.0, v, c, 0); err != nil || q != 3 {
		t.Errorf("quantile %v %v", q, err)
	}
	if f, err := KaplanMeierAt(2.5, v, c, 0); err != nil || f != c[1] {
		t.Errorf("at %v %v", f, err)
	}
	var ie *InvalidInputError
	if _, err := KaplanMeierQuantile(1.0, v, c, 0); !errors.As(err, &ie) || ie.Name != "p" {
		t.Errorf("p: %v", err)
	}
	if _, err := KaplanMeier([]float64{1, 2}, []bool{false, false}, CensoringRight, make([]int, 2), nil, nil, nil); !errors.Is(err, ErrNoValue) {
		t.Errorf("no value: %v", err)
	}
	if _, err := KaplanMeierMean([]float64{1, 2}, []bool{true}, CensoringRight, make([]int, 2)); !errors.As(err, &ie) || ie.Name != "detected" {
		t.Errorf("detected: %v", err)
	}
	if _, err := KaplanMeierInterval(0.4, 0.02, CensoringRight, 1.5); !errors.As(err, &ie) || ie.Name != "level" {
		t.Errorf("level: %v", err)
	}
}

func censoredOption(s string) Censoring {
	if strings.HasPrefix(s, "left") {
		return CensoringLeft
	}
	return CensoringRight
}

func censoredField(rows [][]string, name, opt, field string) float64 {
	for _, f := range rows {
		if f[1] == name && f[2] == opt && f[5] == field {
			return num(f[6])
		}
	}
	return math.NaN()
}

func TestLogrankReplay(t *testing.T) {
	rows := censoredRows(t, "lr")
	if len(rows) == 0 {
		t.Fatal("no lr rows")
	}
	for _, f := range rows {
		if f[5] != "score" {
			continue
		}
		x, xd := parseData(t, f[3])
		y, yd := parseData(t, f[4])
		w := CensoredWeightLogrank
		if strings.HasSuffix(f[2], "gehan") {
			w = CensoredWeightGehan
		}
		run := func(a Alternative) LogrankResult[float64] {
			r, err := LogrankTest(x, xd, y, yd, censoredOption(f[2]), w, a, make([]int, len(x)+len(y)))
			if err != nil {
				t.Fatal(err)
			}
			return r
		}
		r := run(AlternativeTwoSided)
		closeRel(t, f[1]+" score", r.Score, censoredField(rows, f[1], f[2], "score"), 1e-13)
		closeRel(t, f[1]+" variance", r.Variance, censoredField(rows, f[1], f[2], "variance"), 1e-13)
		closeRel(t, f[1]+" statistic", r.Statistic, censoredField(rows, f[1], f[2], "statistic"), 1e-13)
		closeRel(t, f[1]+" p_two", r.PValue, censoredField(rows, f[1], f[2], "p_two"), 1e-12)
		closeRel(t, f[1]+" p_less", run(AlternativeLess).PValue, censoredField(rows, f[1], f[2], "p_less"), 1e-12)
		closeRel(t, f[1]+" p_greater", run(AlternativeGreater).PValue, censoredField(rows, f[1], f[2], "p_greater"), 1e-12)
	}
}

func TestGeneralizedKendallReplay(t *testing.T) {
	rows := censoredRows(t, "gk")
	if len(rows) == 0 {
		t.Fatal("no gk rows")
	}
	for _, f := range rows {
		if f[5] != "score" {
			continue
		}
		x, xd := parseData(t, f[3])
		y, yd := parseData(t, f[4])
		xc, yc, _ := strings.Cut(f[2], "|")
		run := func(a Alternative) CensoredKendall[float64] {
			r, err := GeneralizedKendall(x, xd, censoredOption(xc), y, yd, censoredOption(yc), a)
			if err != nil {
				t.Fatal(err)
			}
			return r
		}
		r := run(AlternativeTwoSided)
		closeRel(t, f[1]+" score", r.Score, censoredField(rows, f[1], f[2], "score"), 1e-13)
		closeRel(t, f[1]+" variance", r.Variance, censoredField(rows, f[1], f[2], "variance"), 1e-13)
		closeRel(t, f[1]+" tau", r.Tau, censoredField(rows, f[1], f[2], "tau"), 1e-13)
		closeRel(t, f[1]+" statistic", r.Statistic, censoredField(rows, f[1], f[2], "statistic"), 1e-13)
		closeRel(t, f[1]+" p_two", r.PValue, censoredField(rows, f[1], f[2], "p_two"), 1e-12)
		closeRel(t, f[1]+" p_less", run(AlternativeLess).PValue, censoredField(rows, f[1], f[2], "p_less"), 1e-12)
		closeRel(t, f[1]+" p_greater", run(AlternativeGreater).PValue, censoredField(rows, f[1], f[2], "p_greater"), 1e-12)
	}
}

func TestTwoSampleCensoredErrors(t *testing.T) {
	v, d, y := []float64{1, 2, 3}, []bool{true, false, true}, []float64{4, 5}
	o := make([]int, 5)
	check := func(err error, name string) {
		t.Helper()
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != name {
			t.Errorf("want invalid %s, got %v", name, err)
		}
	}
	_, err := LogrankTest(v, d[:1], y, []bool{true, true}, CensoringRight, CensoredWeightLogrank, AlternativeTwoSided, o)
	check(err, "x_detected")
	_, err = LogrankTest(v, d, y, []bool{true, true}, CensoringRight, CensoredWeightLogrank, AlternativeTwoSided, o[:4])
	check(err, "order")
	_, err = GeneralizedKendall(v, d, CensoringRight, y, []bool{true, true}, CensoringRight, AlternativeTwoSided)
	check(err, "y")
	_, err = GeneralizedKendall(v, []bool{false, false, false}, CensoringRight, v, d, CensoringRight, AlternativeTwoSided)
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Errorf("want no value, got %v", err)
	}
}
