package stats

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// ecdfRows reads the reference rows of tests/fixtures/ecdf_tests.tsv in place.
func ecdfRows(t *testing.T, kind string) [][]string {
	t.Helper()
	raw := repoFile(t, "tests/fixtures/ecdf_tests.tsv")
	var rows [][]string
	for _, line := range strings.Split(string(raw), "\n") {
		f := strings.Split(line, "\t")
		if len(f) == 4 && f[0] == kind {
			rows = append(rows, f)
		}
	}
	return rows
}

func ecdfInvalid(t *testing.T, err error, name string) {
	t.Helper()
	var e *InvalidInputError
	if !errors.As(err, &e) || e.Name != name {
		t.Errorf("want invalid %s, got %v", name, err)
	}
}

func TestKolmogorovExactReplay(t *testing.T) {
	rows := ecdfRows(t, "ks_volume")
	if len(rows) < 10 {
		t.Fatal("too few ks_volume rows")
	}
	for _, r := range rows {
		n, err1 := strconv.Atoi(r[1])
		if err1 != nil {
			t.Fatal(err1)
		}
		a, b, _ := strings.Cut(r[2], "/")
		pa, err2 := strconv.ParseFloat(a, 64)
		if err2 != nil {
			t.Fatal(err2)
		}
		pb, err3 := strconv.ParseFloat(b, 64)
		if err3 != nil {
			t.Fatal(err3)
		}
		d := pa / pb
		p, err := KolmogorovExactSF(n, d, make([]float64, KSOneSampleWorkLen(n)))
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(1-p-num(r[3])) >= 1e-12 {
			t.Errorf("n=%d d=%v: %v vs %v", n, d, 1-p, num(r[3]))
		}
	}
}

func TestAndersonDarlingSFReplay(t *testing.T) {
	rows := ecdfRows(t, "ad_sf")
	if len(rows) < 8 {
		t.Fatal("too few ad_sf rows")
	}
	for _, r := range rows {
		copies, err1 := strconv.Atoi(r[1])
		if err1 != nil {
			t.Fatal(err1)
		}
		x := num(r[2])
		got, err := AndersonDarlingSF(x, copies)
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(got-num(r[3])) >= 1e-8 {
			t.Errorf("copies=%d x=%v: %v vs %v", copies, x, got, num(r[3]))
		}
		a, err2 := AndersonDarlingSFAt(x, copies, 0.5)
		if err2 != nil {
			t.Fatal(err2)
		}
		b, err3 := AndersonDarlingSFAt(x, copies, 0.8)
		if err3 != nil {
			t.Fatal(err3)
		}
		if math.Abs(a-b) >= 1e-9 {
			t.Errorf("contour at %v: %v %v", x, a, b)
		}
	}
	if v, e := AndersonDarlingSF(0.0, 1); e != nil {
		t.Fatal(e)
	} else if v != 1 {
		t.Errorf("sf(0) = %v", v)
	}
}

func TestLimitLawsAgree(t *testing.T) {
	for _, x := range []float64{0.3, 0.7, 1.0, 1.5, 2.5} {
		k, err := KolmogorovSF(x)
		if err != nil || k < 0 || k > 1 {
			t.Errorf("kolmogorov %v %v", k, err)
		}
		v, err := KuiperSF(x)
		if err != nil || v < 0 || v > 1 || v < k {
			t.Errorf("kuiper %v %v (kolmogorov %v)", v, err, k)
		}
	}
	// the two series forms meet at x = 1
	lo, err1 := KolmogorovSF(math.Nextafter(1, 0))
	if err1 != nil {
		t.Fatal(err1)
	}
	hi, err2 := KolmogorovSF(1.0)
	if err2 != nil {
		t.Fatal(err2)
	}
	if math.Abs(lo-hi) > 1e-12 {
		t.Errorf("kolmogorov forms: %v %v", lo, hi)
	}
}

func TestTwoSampleExactEqualsEnumeration(t *testing.T) {
	x, y := []float64{1, 4, 5}, []float64{2, 3, 6, 7}
	r, err := KSTwoSample(x, y, MethodExact, make([]float64, len(x)+2*len(y)+1))
	if err != nil {
		t.Fatal(err)
	}
	// full enumeration of the 35 ways to split the pooled ranks
	pool := []float64{1, 2, 3, 4, 5, 6, 7}
	stat := func(a []float64) float64 {
		in := map[float64]bool{}
		for _, v := range a {
			in[v] = true
		}
		var fx, fy, best float64
		for _, v := range pool {
			if in[v] {
				fx += 1.0 / 3.0
			} else {
				fy += 1.0 / 4.0
			}
			best = math.Max(best, math.Abs(fx-fy))
		}
		return best
	}
	hit, all := 0, 0
	for mask := 0; mask < 128; mask++ {
		var a []float64
		for i := range pool {
			if mask>>i&1 == 1 {
				a = append(a, pool[i])
			}
		}
		if len(a) != 3 {
			continue
		}
		all++
		if stat(a) >= r.Statistic-1e-12 {
			hit++
		}
	}
	if math.Abs(r.PValue-float64(hit)/float64(all)) > 1e-14 {
		t.Errorf("exact p %v vs %d/%d", r.PValue, hit, all)
	}
}

func TestEcdfTestsBasics(t *testing.T) {
	r, err := KSTwoSample([]float64{1, 2}, []float64{3, 4}, MethodAsymptotic, make([]float64, 4))
	if err != nil || r.Statistic != 1 || r.PValue <= 0 || r.PValue >= 1 {
		t.Errorf("ks two sample %+v %v", r, err)
	}
	k, err := KuiperTwoSample([]float64{1, 2}, []float64{3, 4}, make([]float64, 4))
	if err != nil || k.Statistic != 1 {
		t.Errorf("kuiper two sample %+v %v", k, err)
	}
	u := []float64{0.1, 0.35, 0.5, 0.8, 0.95}
	for name, f := range map[string]func([]float64) (TestResult[float64], error){
		"ks":     func(v []float64) (TestResult[float64], error) { return KSOneSample(v, MethodAsymptotic, nil) },
		"kuiper": KuiperOneSample[float64],
		"ad":     AndersonDarlingOneSample[float64],
	} {
		r, err := f(append([]float64(nil), u...))
		if err != nil || r.PValue < 0 || r.PValue > 1 || r.Statistic <= 0 {
			t.Errorf("%s: %+v %v", name, r, err)
		}
	}
	ks, err := KSOneSample(append([]float64(nil), u...), MethodExact, make([]float64, KSOneSampleWorkLen(5)))
	if err != nil || ks.PValue <= 0 || ks.PValue > 1 {
		t.Errorf("ks exact %+v %v", ks, err)
	}
	data := []float64{1, 2, 3, 4, 5, 6, 7, 8, 2.5, 6.5}
	a, err := AndersonDarlingKSample(data, []int{5, 5}, make([]float64, 20))
	if err != nil || a.Mean != 1 || a.Variance <= 0 || a.PValue < 0 || a.PValue > 1 {
		t.Errorf("ad k sample %+v %v", a, err)
	}
	b, err1 := AndersonDarlingKSample([]float64{5, 6, 7, 8, 9, 1, 2, 3, 4, 5}, []int{5, 5}, make([]float64, 20))
	if err1 != nil {
		t.Fatal(err1)
	}
	_ = b
}

func TestEcdfTestsErrors(t *testing.T) {
	_, err := KolmogorovSF(-1.0)
	ecdfInvalid(t, err, "x")
	_, err = KuiperSF(math.NaN())
	ecdfInvalid(t, err, "x")
	_, err = KolmogorovExactSF(0, 0.5, nil)
	ecdfInvalid(t, err, "n")
	_, err = KolmogorovExactSF(5, 0.2, make([]float64, 3))
	ecdfInvalid(t, err, "scratch")
	_, err = KSOneSample([]float64{0.5, 1.5}, MethodAsymptotic, nil)
	ecdfInvalid(t, err, "cdf_values")
	_, err = AndersonDarlingOneSample([]float64{0, 0.5})
	ecdfInvalid(t, err, "cdf_values")
	_, err = KSTwoSample([]float64{1, 2}, []float64{2, 3}, MethodExact, make([]float64, 9))
	ecdfInvalid(t, err, "method")
	_, err = KSTwoSample([]float64{}, []float64{2, 3}, MethodAsymptotic, make([]float64, 9))
	ecdfInvalid(t, err, "x")
	_, err = KuiperTwoSample([]float64{1, 2}, []float64{2, 3}, make([]float64, 3))
	ecdfInvalid(t, err, "scratch")
	_, err = AndersonDarlingSF(1.0, 0)
	ecdfInvalid(t, err, "copies")
	_, err = AndersonDarlingSF(math.NaN(), 1)
	ecdfInvalid(t, err, "x")
	_, err = AndersonDarlingSFAt(1.0, 1, 1.5)
	ecdfInvalid(t, err, "c")
	_, err = AndersonDarlingKSample([]float64{1, 2, 3, 4}, []int{2, 3}, make([]float64, 8))
	ecdfInvalid(t, err, "sizes")
	_, err = AndersonDarlingKSample([]float64{1, 1, 1, 1}, []int{2, 2}, make([]float64, 8))
	var nv *NoValueError
	if !errors.As(err, &nv) {
		t.Errorf("want no value, got %v", err)
	}
}
