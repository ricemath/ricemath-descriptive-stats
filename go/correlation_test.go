package stats

import (
	"math"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"
)

func both(t *testing.T, f func(*testing.T, bool)) {
	t.Helper()
	t.Run("f64", func(t *testing.T) { f(t, true) })
	t.Run("f32", func(t *testing.T) { f(t, false) })
}

func replayAll[T Float](t *testing.T, function string, f replayFunc[T], wantRows, wantErrors int) {
	t.Helper()
	rows, errs, _ := replay(t, function, f)
	if rows != wantRows || errs != wantErrors {
		t.Errorf("%s: rows %d, error rows %d, want %d and %d", function, rows, errs, wantRows, wantErrors)
	}
}

func replayCoefficients[T Float](t *testing.T, errorRows int) {
	t.Helper()
	replayAll(t, "pearson", func(x, y []T, _ [5]T) (out[T], error) {
		r, err := Pearson(x, y)
		return val(r), err
	}, 10, errorRows)
	replayAll(t, "spearman", func(x, y []T, _ [5]T) (out[T], error) {
		r, err := Spearman(x, y, make([]T, 3*len(x)))
		return val(r), err
	}, 10, errorRows)
	replayAll(t, "kendall_tau_b", func(x, y []T, _ [5]T) (out[T], error) {
		r, err := KendallTauB(x, y)
		return val(r), err
	}, 10, errorRows)
}

func TestReplayPearsonSpearmanKendallTauB(t *testing.T) {
	both(t, func(t *testing.T, f64 bool) {
		if f64 {
			replayCoefficients[float64](t, 4)
		} else {
			replayCoefficients[float32](t, 5)
		}
	})
}

func coefficients[T Float](x, y []T) ([3]T, error) {
	var r [3]T
	var err error
	if r[0], err = Pearson(x, y); err != nil {
		return r, err
	}
	if r[1], err = Spearman(x, y, make([]T, 3*len(x))); err != nil {
		return r, err
	}
	r[2], err = KendallTauB(x, y)
	return r, err
}

func mapSlice[T Float](v []T, f func(T) T) []T {
	out := make([]T, len(v))
	for i, a := range v {
		out[i] = f(a)
	}
	return out
}

func sample6[T Float]() (x, y []T) {
	return []T{1, 4, 2.5, 8, 5, 3}, []T{2, 3.5, 1, 9, 4, 4}
}

func propertiesCoefficients[T Float](t *testing.T) {
	x, y := sample6[T]()
	original, err := coefficients(x, y)
	reverse, err2 := coefficients(y, x)
	shifted, err3 := coefficients(x, mapSlice(y, func(v T) T { return T(3*v) + 7 }))
	negative, err4 := coefficients(x, mapSlice(y, func(v T) T { return -2 * v }))
	perfect, err5 := coefficients(x, mapSlice(x, func(v T) T { return T(2*v) + 1 }))
	perm := []int{3, 0, 5, 1, 4, 2}
	px, py := make([]T, 6), make([]T, 6)
	for i, p := range perm {
		px[i], py[i] = x[p], y[p]
	}
	permuted, err6 := coefficients(px, py)
	for _, e := range []error{err, err2, err3, err4, err5, err6} {
		if e != nil {
			t.Fatal(e)
		}
	}
	eps := epsilon[T]()
	for i, r := range original {
		sym, perfectBound := T(0), T(0)
		if i == 0 {
			sym, perfectBound = 2*eps, 4*eps
		}
		if abs(r-reverse[i]) > sym || abs(r-shifted[i]) > 4*eps || abs(r+negative[i]) > 4*eps ||
			abs(r-permuted[i]) > sym || abs(perfect[i]-1) > perfectBound {
			t.Errorf("coefficient %d: property violated", i)
		}
	}
	for _, rs := range [][3]T{original, reverse, shifted, negative, perfect, permuted} {
		for _, r := range rs {
			if r < -1 || r > 1 {
				t.Errorf("out of range: %v", r)
			}
		}
	}
}

func TestPearsonSpearmanKendallTauBProperties(t *testing.T) {
	both(t, func(t *testing.T, f64 bool) {
		if f64 {
			propertiesCoefficients[float64](t)
		} else {
			propertiesCoefficients[float32](t)
		}
	})
}

func isInvalid(err error, name string) bool { return errorOK("InvalidInput:"+name, err) }

func validation[T Float](t *testing.T) {
	x, y := sample6[T]()
	ones := []T{1, 1, 1, 1, 1, 1}
	for _, f := range []func(x, y []T) (T, error){Pearson[T], KendallTauB[T]} {
		if _, err := f(x, ones); !errorOK("NoValue", err) {
			t.Error("constant y", err)
		}
		if _, err := f(x, y[:5]); !isInvalid(err, "y") {
			t.Error("short y", err)
		}
		if _, err := f([]T{1}, []T{1}); !isInvalid(err, "x") {
			t.Error("short x", err)
		}
	}
	scratch := make([]T, 18)
	if _, err := Spearman(x, ones, scratch); !errorOK("NoValue", err) {
		t.Error(err)
	}
	if _, err := Spearman(x, y[:5], scratch); !isInvalid(err, "y") {
		t.Error(err)
	}
	if _, err := Spearman([]T{1}, []T{1}, scratch); !isInvalid(err, "x") {
		t.Error(err)
	}
	if _, err := Spearman(x, y, scratch[:17]); !isInvalid(err, "scratch") {
		t.Error(err)
	}
}

func TestPearsonSpearmanKendallTauBInputValidation(t *testing.T) {
	both(t, func(t *testing.T, f64 bool) {
		if f64 {
			validation[float64](t)
		} else {
			validation[float32](t)
		}
	})
	// The pair-count limit is checked before entering the quadratic loop.
	x := make([]float32, 5794)
	for i := range x {
		x[i] = 1
	}
	if _, err := KendallTauB(x, x); !isInvalid(err, "x") {
		t.Fatal(err)
	}
}

func normalization[T Float](t *testing.T) {
	for n := 2; n <= 12; n++ {
		x, y, neg := make([]T, n), make([]T, n), make([]T, n)
		for i := range x {
			x[i] = T(i)
			y[i] = T(2*x[i]) + 1
			neg[i] = -y[i]
		}
		for _, c := range []struct {
			y    []T
			want T
		}{{y, 1}, {neg, -1}} {
			rho, err := Spearman(x, c.y, make([]T, 3*n))
			tau, err2 := KendallTauB(x, c.y)
			if err != nil || err2 != nil || rho != c.want || tau != c.want {
				t.Errorf("n=%d: %v %v %v %v", n, rho, err, tau, err2)
			}
		}
	}
}

func TestSpearmanKendallTauBIdenticalRankNormalization(t *testing.T) {
	normalization[float64](t)
	normalization[float32](t)
}

// ---- correlation_tests.tsv

func dataRows(t *testing.T, name string) [][]string {
	t.Helper()
	b, err := os.ReadFile(filepath.Clean("../tests/data/" + name))
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, l := range strings.Split(string(b), "\n") {
		if l != "" && !strings.HasPrefix(l, "#") {
			rows = append(rows, strings.Split(l, "\t"))
		}
	}
	return rows
}

func parseList[T Float](s string) []T {
	var out []T
	for _, v := range strings.Split(s, ",") {
		if v != "" {
			out = append(out, fromF64[T](num(v)))
		}
	}
	return out
}

func callTest[T Float](name string, x, y []T, a Alternative, room int) (TestResult[T], error) {
	if name == "pearson_test" {
		return PearsonTest(x, y, a)
	}
	return SpearmanTest(x, y, a, make([]T, room))
}

func oracleRow[T Float](t *testing.T, c []string, counts *[4]int) {
	t.Helper()
	f, alt, errName := c[0], c[1], c[5]
	a := map[string]Alternative{"less": AlternativeLess, "greater": AlternativeGreater}[alt]
	x, y := parseList[T](c[2]), parseList[T](c[3])
	room, err := strconv.Atoi(c[4])
	if err != nil {
		t.Fatal(err)
	}
	res, err := callTest(f, x, y, a, room)
	idx := 0
	if f == "spearman_test" {
		idx = 2
	}
	if errName != "-" {
		counts[idx+1]++
		want := "InvalidInput:" + errName
		if errName == "NoValue" {
			want = errName
		}
		if !errorOK(want, err) {
			t.Errorf("wrong error: %v: %v", c, err)
		}
		return
	}
	counts[idx]++
	if err != nil {
		t.Fatalf("%v: %v", c, err)
	}
	expected := toF64(fromF64[T](num(c[7])))
	scale := num(c[8])
	bound := num(c[9]) * toF64(epsilon[T]()) * scale
	p := toF64(res.PValue)
	if !within(math.Abs(p-expected), bound) || !within(math.Abs(p-num(c[10])), 1e-6*(1+scale)+bound) ||
		!within(math.Abs(toF64(res.Statistic)-num(c[6])), 64*toF64(epsilon[T]())) || res.PValue < 0 || res.PValue > 1 {
		t.Errorf("%v: %v, bound %g", c, res, bound)
	}
	var coef T
	if f == "pearson_test" {
		coef, err = Pearson(x, y)
	} else {
		coef, err = Spearman(x, y, make([]T, 3*len(x)))
	}
	if err != nil {
		t.Fatal(err)
	}
	if res.Statistic != coef {
		t.Errorf("%v: statistic differs from the coefficient", c)
	}
}

func oracleTests[T Float](t *testing.T, file string) {
	var counts [4]int
	for _, c := range dataRows(t, file) {
		if len(c) != 11 {
			t.Fatalf("row shape: %v", c)
		}
		oracleRow[T](t, c, &counts)
	}
	t.Logf("%s: rows %v", file, counts)
	if counts != [4]int{16, 11, 16, 12} {
		t.Errorf("counts %v", counts)
	}
}

func TestPearsonTestSpearmanTestOracle(t *testing.T) {
	t.Run("f64", func(t *testing.T) { oracleTests[float64](t, "correlation_tests.tsv") })
	t.Run("f32", func(t *testing.T) { oracleTests[float32](t, "correlation_tests_f32.tsv") })
}

func propertiesTests[T Float](t *testing.T) {
	x, y := sample6[T]()
	bound := 64 * epsilon[T]()
	for _, f := range []string{"pearson_test", "spearman_test"} {
		for _, ys := range [][]T{y, x, mapSlice(x, func(v T) T { return -v }), {1, -1, 0, 0, -1, 1}} {
			get := func(a, b []T, alt Alternative) TestResult[T] {
				r, err := callTest(f, a, b, alt, 18)
				if err != nil {
					t.Fatal(err)
				}
				return r
			}
			less, greater := get(x, ys, AlternativeLess).PValue, get(x, ys, AlternativeGreater).PValue
			two := get(x, ys, AlternativeTwoSided).PValue
			if abs(less+greater-1) > bound || abs(two-2*min(less, greater)) > bound {
				t.Errorf("%s: tails", f)
			}
			for _, alt := range []Alternative{AlternativeLess, AlternativeGreater, AlternativeTwoSided} {
				o, s := get(x, ys, alt), get(ys, x, alt)
				if abs(o.PValue-s.PValue) > bound || abs(o.Statistic-s.Statistic) > bound {
					t.Errorf("%s: symmetry", f)
				}
			}
			if abs(greater-get(x, mapSlice(ys, func(v T) T { return -v }), AlternativeLess).PValue) > bound {
				t.Errorf("%s: negation", f)
			}
		}
	}
}

func TestPearsonTestSpearmanTestProperties(t *testing.T) {
	t.Run("f64", propertiesTests[float64])
	t.Run("f32", propertiesTests[float32])
}

// ---- kendall_merge.tsv

func mergeProperties[T Float](t *testing.T) {
	seed := uint32(17)
	for _, n := range []int{2, 3, 7, 16, 31, 64, 127, 256, 511, 1000, 2000} {
		sample := func() []T {
			v := make([]T, n)
			for i := range v {
				seed = seed*1664525 + 1013904223
				v[i] = T(seed % 37)
			}
			return v
		}
		x, y := sample(), sample()
		x0, y0 := append([]T(nil), x...), append([]T(nil), y...)
		scratch := make([]T, 3*n+1)
		for i := range scratch {
			scratch[i] = maxOf[T]()
		}
		want, err := KendallTauB(x, y)
		got, err2 := KendallTauBMerge(x, y, scratch)
		swapped, err3 := KendallTauBMerge(y, x, scratch)
		neg, err4 := KendallTauBMerge(x, mapSlice(y, func(v T) T { return -v }), scratch)
		if err != nil || err2 != nil || err3 != nil || err4 != nil {
			t.Fatal(err, err2, err3, err4)
		}
		if math.Float64bits(toF64(got)) != math.Float64bits(toF64(want)) || swapped != got || neg != -got ||
			scratch[3*n] != maxOf[T]() {
			t.Errorf("n=%d: %v %v %v %v", n, got, want, swapped, neg)
		}
		for i := range x {
			if x[i] != x0[i] || y[i] != y0[i] {
				t.Fatal("input modified")
			}
		}
	}
}

func TestKendallTauBMergeProperties(t *testing.T) {
	t.Run("f64", mergeProperties[float64])
	t.Run("f32", mergeProperties[float32])
}

func mergeOracle[T Float](t *testing.T, file string) {
	var ok, bad int
	for _, c := range dataRows(t, file) {
		if len(c) != 9 || c[0] != "kendall_tau_b_merge" {
			t.Fatalf("row shape: %v", c)
		}
		list := func(s string) []T {
			if s == "-" {
				return nil
			}
			return parseList[T](s)
		}
		room, err := strconv.Atoi(c[3])
		if err != nil {
			t.Fatal(err)
		}
		scratch := make([]T, room)
		for i := range scratch {
			scratch[i] = T(math.NaN())
		}
		got, err := KendallTauBMerge(list(c[1]), list(c[2]), scratch)
		if c[4] != "-" {
			bad++
			if !errorOK(c[4], err) {
				t.Errorf("%v: %v", c, err)
			}
			continue
		}
		ok++
		oracle, scale := num(c[5]), num(c[6])
		if err != nil || !within(math.Abs(toF64(got)-oracle), num(c[7])*toF64(epsilon[T]())*scale) ||
			math.IsNaN(num(c[8])) || !within(math.Abs(num(c[8])-oracle), 1e-6*scale) {
			t.Errorf("%v: %v %v", c, got, err)
		}
	}
	t.Logf("%s: %d value rows, %d error rows", file, ok, bad)
	if ok != 14 || bad != 10 {
		t.Errorf("counts %d %d", ok, bad)
	}
}

func TestKendallTauBMergeOracleAndErrors(t *testing.T) {
	t.Run("f64", func(t *testing.T) { mergeOracle[float64](t, "kendall_merge.tsv") })
	t.Run("f32", func(t *testing.T) { mergeOracle[float32](t, "kendall_merge_f32.tsv") })
}

func TestKendallTauBMergeCountLimit(t *testing.T) {
	x := make([]float32, 5794)
	for i := range x {
		x[i] = 1
	}
	if _, err := KendallTauBMerge(x, x, nil); !isInvalid(err, "x") {
		t.Fatal(err)
	}
}
