package stats

import "testing"

// Given reference samples, when whole-task records run, then their fields match the existing statistical calls.
func TestWholeTaskMatchesCalls(t *testing.T) {
	for _, row := range sRows(t, "mom") {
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
