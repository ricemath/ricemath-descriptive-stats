package stats

import "testing"

// Given reference samples, when whole-task records run, then their fields match the existing statistical calls.
func TestWholeTaskMatchesCalls(t *testing.T) {
	for _, row := range sRows(t, "moments") {
		x := parseList[float64](row[2])
		if len(x) < 4 {
			continue
		}
		s, err := DescribeSample(x, 0.95, make([]float64, len(x)))
		if err != nil {
			t.Fatal(err)
		}
		m, err := Mean(x)
		if err != nil {
			t.Fatal(err)
		}
		if s.Mean != m || s.Count != len(x) {
			t.Fatalf("summary: %+v", s)
		}
	}
}

// Given streaming reference rows, when a slice is pushed, then it equals individual pushes.
func TestStreamingSliceReplay(t *testing.T) {
	for _, row := range sRows(t, "cov") {
		x, y := parseList[float64](row[2]), parseList[float64](row[3])
		a, b := NewRunningCovariance[float64](), NewRunningCovariance[float64]()
		if err := a.PushSlice(x, y); err != nil {
			t.Fatal(err)
		}
		for i := range x {
			if err := b.Push(x[i], y[i]); err != nil {
				t.Fatal(err)
			}
		}
		if *a != *b {
			t.Fatal("covariance slice differs")
		}
	}
	for _, row := range sRows(t, "ewm") {
		a, err := NewExponentialMoments(num(row[2]))
		if err != nil {
			t.Fatal(err)
		}
		b := *a
		x := parseList[float64](row[3])
		if err := a.PushSlice(x); err != nil {
			t.Fatal(err)
		}
		for _, v := range x {
			if err := b.Push(v); err != nil {
				t.Fatal(err)
			}
		}
		if *a != b {
			t.Fatal("exponential slice differs")
		}
	}
}

// Given oracle t-test rows, when comparison records run, then test fields replay the oracle and effects agree with the direct calls.
func TestWholeTaskComparisonReplay(t *testing.T) {
	counts := map[string]int{}
	for _, row := range dataRows(t, "t_tests.tsv") {
		x, y, conf := parseList[float64](row[1]), parseList[float64](row[2]), num(row[5])
		var stat, df, p, estimate, se, low, high float64
		switch row[0] {
		case "t_test_two_sample":
			if ratioVariances(row[4]) != VariancesWelch {
				continue
			}
			c, err := CompareTwoGroups(x, y, conf)
			if err != nil {
				t.Fatal(err)
			}
			d, err := CohenD(x, y)
			if err != nil {
				t.Fatal(err)
			}
			g, err := HedgesG(x, y)
			if err != nil {
				t.Fatal(err)
			}
			mx, err := Mean(x)
			if err != nil {
				t.Fatal(err)
			}
			my, err := Mean(y)
			if err != nil {
				t.Fatal(err)
			}
			if c.CohenD != d || c.HedgesG != g || c.MeanX != mx || c.MeanY != my || c.CountX != len(x) || c.CountY != len(y) {
				t.Fatalf("group record: %+v", c)
			}
			n1, n2 := float64(len(x)), float64(len(y))
			hw := normalQuantile(conf) * sqrt((n1+n2)/(n1*n2)+g*g/(2*(n1+n2)))
			if c.GLow != g-hw || c.GHigh != g+hw {
				t.Fatal("g interval")
			}
			stat, df, p, estimate, low, high = c.T, c.DF, c.PTwoSided, c.Difference, c.DifferenceLow, c.DifferenceHigh
			se = (low - high) / (num(row[13]) - num(row[14])) * num(row[12])
		case "t_test_paired":
			c, err := ComparePaired(y, x, conf)
			if err != nil {
				t.Fatal(err)
			}
			stat, df, p, estimate, low, high = c.T, c.DF, c.PTwoSided, c.MeanDifference, c.DifferenceLow, c.DifferenceHigh
			se = c.SDDifference / sqrt(float64(c.Count))
			dz := estimate / c.SDDifference
			n := float64(len(x))
			hw := normalQuantile(conf) * sqrt(1/n+dz*dz/(2*n))
			if c.Count != len(x) || c.EffectDz != dz || c.DzLow != dz-hw || c.DzHigh != dz+hw {
				t.Fatalf("paired record: %+v", c)
			}
		default:
			continue
		}
		tCheck(t, TTestResult[float64]{Statistic: stat, DF: df, PTwoSided: p,
			PLess: num(row[9]), PGreater: num(row[10]), Estimate: estimate, StandardError: se, CILow: low, CIHigh: high}, row[6:], row[0])
		counts[row[0]]++
	}
	if counts["t_test_paired"] == 0 || counts["t_test_two_sample"] == 0 {
		t.Fatal("no comparison replay rows")
	}
}
