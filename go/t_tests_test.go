package stats

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"
)

// Replay of tests/data/t_tests.tsv (read in place) with the tolerances of tests/t_tests.rs.

func tNear(t *testing.T, got, want, tol, scale float64, what, line string) {
	t.Helper()
	if !(math.Abs(got-want) <= tol*scale+1e-300) {
		t.Errorf("%s: got %v want %v: %s", what, got, want, line)
	}
}

func tSummary[T Float](s string) (mean, sd T, n int) {
	p := strings.Split(s, ",")
	return fromF64[T](num(p[0])), fromF64[T](num(p[1])), int(num(p[2]))
}

func tCheck(t *testing.T, r TTestResult[float64], f []string, line string) {
	t.Helper()
	v := make([]float64, len(f))
	for i, s := range f {
		v[i] = num(s)
	}
	hw := (v[8] - v[7]) / 2
	scale := math.Abs(v[5]) + hw
	tNear(t, r.Statistic, v[0], 1e-12, math.Max(math.Abs(v[0]), 1e-3), "statistic", line)
	tNear(t, r.DF, v[1], 1e-12, math.Abs(v[1]), "df", line)
	tNear(t, r.PTwoSided, v[2], 1e-10, v[2], "p_two_sided", line)
	tNear(t, r.PLess, v[3], 1e-10, v[3], "p_less", line)
	tNear(t, r.PGreater, v[4], 1e-10, v[4], "p_greater", line)
	tNear(t, r.Estimate, v[5], 1e-10, scale, "estimate", line)
	tNear(t, r.StandardError, v[6], 1e-10, v[6], "standard_error", line)
	tNear(t, r.CILow, v[7], 1e-10, scale, "ci_low", line)
	tNear(t, r.CIHigh, v[8], 1e-10, scale, "ci_high", line)
}

func TestTTestsOracleRows(t *testing.T) {
	count := 0
	for _, c := range dataRows(t, "t_tests.tsv") {
		line := strings.Join(c, "\t")
		mu0, conf := num(c[3]), num(c[5])
		v := ratioVariances(c[4])
		rest := c[6:]
		var r TTestResult[float64]
		var err error
		switch c[0] {
		case "t_test_one_sample":
			r, err = TTestOneSample(parseList[float64](c[1]), mu0, conf)
		case "t_test_paired":
			r, err = TTestPaired(parseList[float64](c[1]), parseList[float64](c[2]), conf)
		case "t_test_two_sample":
			r, err = TTestTwoSample(parseList[float64](c[1]), parseList[float64](c[2]), v, conf)
		case "t_test_one_sample_from_summary":
			m, sd, n := tSummary[float64](c[1])
			r, err = TTestOneSampleFromSummary(m, sd, n, mu0, conf)
		case "t_test_two_sample_from_summary":
			m1, s1, n1 := tSummary[float64](c[1])
			m2, s2, n2 := tSummary[float64](c[2])
			r, err = TTestTwoSampleFromSummary(m1, s1, n1, m2, s2, n2, v, conf)
		default:
			var got float64
			x, y := parseList[float64](c[1]), parseList[float64](c[2])
			if c[0] == "cohen_d" {
				got, err = CohenD(x, y)
			} else {
				got, err = HedgesG(x, y)
			}
			if err != nil {
				t.Fatalf("%s: %v", line, err)
			}
			tNear(t, got, num(rest[0]), 1e-12, math.Abs(num(rest[0])), c[0], line)
			count++
			continue
		}
		if err != nil {
			t.Fatalf("%s: %v", line, err)
		}
		tCheck(t, r, rest, line)
		count++
	}
	if count < 200 {
		t.Fatalf("rows: %d", count)
	}
}

func TestTTestsInvalidInput(t *testing.T) {
	if _, err := TTestOneSample([]float64{1, 2, 3}, 0, 1.5); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("confidence: %v", err)
	}
	if _, err := TTestTwoSample([]float64{1}, []float64{1, 2}, VariancesWelch, 0.95); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("short x: %v", err)
	}
	if _, err := TTestOneSample([]float64{2, 2, 2}, 0, 0.95); !errors.Is(err, ErrNoValue) {
		t.Errorf("no spread: %v", err)
	}
	if _, err := CohenD([]float64{1, 2}, []float64{1, math.NaN()}); !errors.Is(err, ErrInvalidInput) {
		t.Errorf("nan: %v", err)
	}
}

func ExampleTTestOneSample() {
	r, err1 := TTestOneSample([]float64{4.8, 5.1, 5.3, 4.9, 5.2, 5.0}, 5.0, 0.95)
	if err1 != nil {
		panic(err1)
	}
	fmt.Printf("t = %.4f\ndf = %.4f\np = %.4f\n", r.Statistic, r.DF, r.PTwoSided)
	// Output:
	// t = 0.6547
	// df = 5.0000
	// p = 0.5416
}
