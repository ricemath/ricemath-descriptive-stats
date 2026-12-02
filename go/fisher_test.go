package stats

import (
	"math"
	"strconv"
	"testing"
)

func fisherReplay[T Float](t *testing.T, errs int, file string) {
	replayAll(t, "fisher_exact", func(_, _ []T, a [5]T) (out[T], error) {
		r, e := FisherExact[T]([2][2]uint64{{count(t, a[0]), count(t, a[1])}, {count(t, a[2]), count(t, a[3])}}, alternative(t, a[4]))
		return tst(r), e
	}, 79-errs, errs)
	var counts [4]int
	for _, f := range dataRows(t, file) {
		if len(f) != 14 {
			t.Fatal("row shape", f)
		}
		var table [2][2]uint64
		for i := range 4 {
			v, e := strconv.ParseUint(f[i+1], 10, 64)
			if e != nil {
				t.Fatal(e)
			}
			table[i/2][i%2] = v
		}
		var l, u T
		var err error
		idx := 0
		if f[0] == "fisher_conditional_odds_ratio" {
			l, err = FisherConditionalOddsRatio[T](table)
		} else {
			idx = 1
			l, u, err = FisherOddsRatioInterval(table, T(num(f[5])), map[string]Alternative{"less": AlternativeLess, "greater": AlternativeGreater}[f[6]])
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
		for i, got := range []T{l, u} {
			if i == 1 && idx == 0 {
				break
			}
			o := num(f[8+2*i])
			r := row{o: o, scale: num(f[9+2*i]), k: 64, x: num(f[12+i]), hasX: true, field: "-"}
			worst := 0.0
			if isFinite(T(o)) {
				if failure := checkValue(r, val(got), nil, &worst); failure != "" {
					t.Error(f, failure)
				}
			} else if !(math.IsNaN(o) && isNaN(got)) && float64(got) != o {
				t.Error(f, got)
			}
		}
	}
	t.Logf("%s replay counts %v", file, counts)
	if counts != [4]int{12, 15, 2, 5} {
		t.Fatal(counts)
	}
}

func TestFisherExactFisherConditionalOddsRatioFisherOddsRatioInterval(t *testing.T) {
	t.Run("f64", func(t *testing.T) { fisherReplay[float64](t, 3, "odds_ratio.tsv") })
	t.Run("f32", func(t *testing.T) { fisherReplay[float32](t, 6, "odds_ratio_f32.tsv") })
}
