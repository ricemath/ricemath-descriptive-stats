package stats

import (
	"math"
	"strconv"
	"testing"
)

func fisherReplay[T Float](t *testing.T, errs int) {
	replayAll(t, "fisher_exact", func(_, _ []T, a [5]T) (out[T], error) {
		table := [2][2]uint64{{count(t, a[0]), count(t, a[1])}, {count(t, a[2]), count(t, a[3])}}
		r, e := FisherExact[T](table, alternative(t, a[4]))
		return tst(r), e
	}, 79-errs, errs)
}

func TestFisherExactReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { fisherReplay[float64](t, 3) })
	t.Run("f32", func(t *testing.T) { fisherReplay[float32](t, 6) })
}

func fisherClose[T Float](t *testing.T, x, y T) {
	t.Helper()
	if abs(x-y) > 64*epsilon[T]()*max(abs(x), abs(y)) {
		t.Errorf("%v != %v", x, y)
	}
}

func TestFisherExactProperties(t *testing.T) {
	get := func(table [2][2]uint64, a Alternative) TestResult[float64] {
		r, e := FisherExact[float64](table, a)
		if e != nil {
			t.Fatal(e)
		}
		return r
	}
	table := [2][2]uint64{{8, 2}, {1, 5}}
	for _, a := range []Alternative{AlternativeTwoSided, AlternativeLess, AlternativeGreater} {
		r := get(table, a)
		tr := get([2][2]uint64{{8, 1}, {2, 5}}, a)
		opposite := map[Alternative]Alternative{AlternativeLess: AlternativeGreater, AlternativeGreater: AlternativeLess, AlternativeTwoSided: AlternativeTwoSided}[a]
		swapped := get([2][2]uint64{{1, 5}, {8, 2}}, opposite)
		fisherClose(t, r.Statistic, tr.Statistic)
		fisherClose(t, r.PValue, tr.PValue)
		fisherClose(t, r.Statistic, 1/swapped.Statistic)
		fisherClose(t, r.PValue, swapped.PValue)
		empty := get([2][2]uint64{}, a)
		if !math.IsNaN(empty.Statistic) || empty.PValue != 1 {
			t.Fatal(empty)
		}
	}
	less, greater := get(table, AlternativeLess).PValue, get(table, AlternativeGreater).PValue
	mass := less - get([2][2]uint64{{7, 3}, {2, 4}}, AlternativeLess).PValue
	fisherClose(t, less+greater-mass, 1)
	if get(table, AlternativeTwoSided).PValue < min(less, greater) {
		t.Fatal("two-sided bound")
	}
	if !math.IsInf(get([2][2]uint64{{3, 0}, {0, 3}}, AlternativeTwoSided).Statistic, 1) {
		t.Fatal("infinite odds")
	}
	fisherClose(t, get([2][2]uint64{{3, 3}, {3, 3}}, AlternativeTwoSided).PValue, 1)
}

func TestFisherExactCountLimitsAndOverflow(t *testing.T) {
	for _, table := range [][2][2]uint64{{{1 << 52, 1 << 52}, {0, 1}}, {{1 << 52, 1 << 52}, {0, 0}}, {{math.MaxUint64, 1}, {0, 0}}} {
		_, err := FisherExact[float64](table, AlternativeLess)
		if !isInvalid(err, "table") {
			t.Fatal(err)
		}
		_, err = FisherConditionalOddsRatio[float64](table)
		if !isInvalid(err, "table") {
			t.Fatal(err)
		}
		_, _, err = FisherOddsRatioInterval(table, math.NaN(), AlternativeLess)
		if !isInvalid(err, "table") {
			t.Fatal(err)
		}
	}
	_, err := FisherExact[float32]([2][2]uint64{{1 << 23, 1 << 23}, {0, 0}}, AlternativeLess)
	if !isInvalid(err, "table") {
		t.Fatal(err)
	}
}

func oddsCheck[T Float](t *testing.T, got T, o, s, x string) {
	t.Helper()
	oracle, scale, external := num(o), num(s), num(x)
	y, bound := float64(got), 64*float64(epsilon[T]())*scale
	if math.IsNaN(oracle) {
		if !isNaN(got) {
			t.Fatal("expected NaN", got)
		}
		return
	}
	if math.IsInf(oracle, 0) {
		if y != oracle {
			t.Fatal("expected infinity", got)
		}
		return
	}
	if !within(math.Abs(y-oracle), bound) || !within(math.Abs(y-external), bound+math.Abs(oracle-external)) {
		t.Errorf("%g != %g (bound %g)", y, oracle, bound)
	}
}

func oddsReplay[T Float](t *testing.T, file string) {
	var counts [4]int
	for _, f := range dataRows(t, file) {
		if len(f) != 14 {
			t.Fatal("row shape", f)
		}
		var table [2][2]uint64
		for i := 0; i < 4; i++ {
			v, e := strconv.ParseUint(f[i+1], 10, 64)
			if e != nil {
				t.Fatal(e)
			}
			table[i/2][i%2] = v
		}
		a := map[string]Alternative{"less": AlternativeLess, "greater": AlternativeGreater}[f[6]]
		var l, u T
		var err error
		estimate := f[0] == "fisher_conditional_odds_ratio"
		idx := 1
		if estimate {
			idx = 0
			l, err = FisherConditionalOddsRatio[T](table)
		} else {
			l, u, err = FisherOddsRatioInterval(table, T(num(f[5])), a)
		}
		counts[idx]++
		if f[7] != "ok" {
			counts[idx+2]++
			if !isInvalid(err, f[7]) {
				t.Errorf("%v: %v", f, err)
			}
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		oddsCheck(t, l, f[8], f[9], f[12])
		if !estimate {
			oddsCheck(t, u, f[10], f[11], f[13])
		}
	}
	t.Logf("%s replay counts %v", file, counts)
	if counts != [4]int{12, 15, 2, 5} {
		t.Fatal(counts)
	}
}

func oddsTableProperties[T Float](t *testing.T, table [2][2]uint64) {
	swapped := [2][2]uint64{table[1], table[0]}
	estimate, err := FisherConditionalOddsRatio[T](table)
	if err != nil {
		t.Fatal(err)
	}
	reciprocal, err := FisherConditionalOddsRatio[T](swapped)
	if err != nil {
		t.Fatal(err)
	}
	fisherClose(t, estimate, 1/reciprocal)
	for _, a := range []Alternative{AlternativeTwoSided, AlternativeLess, AlternativeGreater} {
		l, u, e := FisherOddsRatioInterval(table, T(0.95), a)
		if e != nil {
			t.Fatal(e)
		}
		widerL, widerU, e := FisherOddsRatioInterval(table, T(0.99), a)
		if e != nil {
			t.Fatal(e)
		}
		if !(l <= estimate && estimate <= u && widerL <= l && widerU >= u) {
			t.Fatal("interval containment")
		}
		if a == AlternativeTwoSided {
			sl, su, e := FisherOddsRatioInterval(swapped, T(0.95), a)
			if e != nil {
				t.Fatal(e)
			}
			fisherClose(t, l, 1/su)
			fisherClose(t, u, 1/sl)
		}
	}
}

func oddsProperties[T Float](t *testing.T) {
	for _, table := range [][2][2]uint64{{{8, 2}, {1, 5}}, {{1, 9}, {11, 3}}, {{250, 250}, {250, 250}}} {
		oddsTableProperties[T](t, table)
	}
	for _, c := range []float64{-1, 0, 1, math.NaN(), math.Inf(1)} {
		_, _, e := FisherOddsRatioInterval([2][2]uint64{{1, 2}, {3, 4}}, T(c), AlternativeLess)
		if !isInvalid(e, "confidence") {
			t.Fatal(e)
		}
	}
}

func TestFisherConditionalOddsRatioFisherOddsRatioInterval(t *testing.T) {
	t.Run("f64", func(t *testing.T) { oddsReplay[float64](t, "odds_ratio.tsv"); oddsProperties[float64](t) })
	t.Run("f32", func(t *testing.T) { oddsReplay[float32](t, "odds_ratio_f32.tsv"); oddsProperties[float32](t) })
}
