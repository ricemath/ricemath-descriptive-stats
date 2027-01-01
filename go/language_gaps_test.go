package stats

import (
	"errors"
	"math"
	"regexp"
	"slices"
	"strings"
	"testing"
)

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
		if !sClose(s.Mean, m, 1e-12, 1) || s.Count != len(x) {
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
		if *a != *b || a.Count() != uint64(len(x)) {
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
		if *a != b || a.Count() != uint64(len(x)) {
			t.Fatal("exponential slice differs")
		}
	}
}

// Given oracle t-test rows, when comparison records run, then test fields replay the oracle and effects agree with the direct calls.
func TestWholeTaskComparisonReplay(t *testing.T) {
	counts := map[string]int{}
	for _, row := range dataRows(t, "t_tests.tsv") {
		x, y, conf := parseList[float64](row[1]), parseList[float64](row[2]), num(row[5])
		var stat, df, p, estimate, low, high float64
		switch row[0] {
		case "t_test_two_sample":
			if ratioVariances(row[4]) != VariancesWelch {
				continue
			}
			c, err := CompareTwoGroups(x, y, conf)
			if err != nil {
				t.Fatal(err)
			}
			checkGroupRecord(t, c, x, y, conf)
			stat, df, p, estimate, low, high = c.T, c.DF, c.PTwoSided, c.Difference, c.DifferenceLow, c.DifferenceHigh

		case "t_test_paired":
			c, err := ComparePaired(y, x, conf)
			if err != nil {
				t.Fatal(err)
			}
			stat, df, p, estimate, low, high = c.T, c.DF, c.PTwoSided, c.MeanDifference, c.DifferenceLow, c.DifferenceHigh
			tNear(t, c.SDDifference, num(row[12])*sqrt(float64(c.Count)), 1e-10, math.Abs(c.SDDifference), "sd", row[0])
			dz := estimate / c.SDDifference
			n := float64(len(x))
			hw := normalQuantile(conf) * sqrt(1/n+dz*dz/(2*n))
			if c.Count != len(x) || c.EffectDz != dz || c.DzLow != dz-hw || c.DzHigh != dz+hw {
				t.Fatalf("paired record: %+v", c)
			}
		default:
			continue
		}
		for i, value := range []float64{stat, df, p, estimate, low, high} {
			col := []int{6, 7, 8, 11, 13, 14}[i]
			want := num(row[col])
			scale := math.Max(math.Abs(want), 1e-3)
			if col >= 11 {
				scale = math.Abs(num(row[11])) + (num(row[14])-num(row[13]))/2
			}
			tNear(t, value, want, 1e-10, scale, "comparison", row[0])
		}
		counts[row[0]]++
	}
	if counts["t_test_paired"] == 0 || counts["t_test_two_sample"] == 0 {
		t.Fatal("no comparison replay rows")
	}
}

func checkGroupRecord(t *testing.T, c GroupComparison[float64], x, y []float64, conf float64) {
	t.Helper()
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
}

// Given the stored plain-API example, when DescribeSample runs, then every field replays its recorded value.
func TestDescribeSamplePlainReplay(t *testing.T) {
	found := false
	for _, row := range dataRows(t, "plain_api.tsv") {
		if !strings.HasPrefix(row[0], "describe_sample(") {
			continue
		}
		found = true
		args := regexp.MustCompile(`describe_sample\(&\[(.*?)\], ([^,]+),`).FindStringSubmatch(row[0])
		if len(args) != 3 {
			t.Fatal("sample arguments")
		}
		x := parseList[float64](strings.ReplaceAll(args[1], " ", ""))
		original := slices.Clone(x)
		work := make([]float64, len(x)+1)
		work[len(x)] = 123
		s, err := DescribeSample(x, num(args[2]), work)
		if err != nil {
			t.Fatal(err)
		}
		if !slices.Equal(x, original) || work[len(x)] != 123 || !slices.IsSorted(work[:len(x)]) {
			t.Fatal("input or work changed incorrectly")
		}
		fields := map[string]float64{
			"count": float64(s.Count), "mean": s.Mean, "variance": s.Variance,
			"std_dev": s.StdDev, "std_error": s.StdError, "mean_low": s.MeanLow, "mean_high": s.MeanHigh,
			"smallest": s.Smallest, "q1": s.Q1, "median": s.Median, "q3": s.Q3, "largest": s.Largest, "iqr": s.IQR,
		}
		if s.Skewness == nil || s.Kurtosis == nil {
			t.Fatal("absent shape")
		}
		fields["skewness"], fields["kurtosis"] = *s.Skewness, *s.Kurtosis
		for name, got := range fields {
			m := regexp.MustCompile(`\b` + name + `: (?:Some\()?([^, )]+)`).FindStringSubmatch(row[1])
			if len(m) != 2 {
				t.Fatal("missing field", name)
			}
			tNear(t, got, num(m[1]), 1e-10, math.Max(math.Abs(num(m[1])), 1), name, row[0])
		}
	}
	if !found {
		t.Fatal("no description replay row")
	}
}

// Given short, constant or invalid samples, when records run, then shape absence and named errors follow the public contracts.
func TestWholeTaskEdges(t *testing.T) {
	x := []float64{1, 2, 4, 8}
	check := func(err error, name string) {
		t.Helper()
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != name {
			t.Fatalf("want %s, got %v", name, err)
		}
	}
	for _, c := range []float64{0, 1, -1, math.NaN(), math.Inf(1)} {
		_, err := DescribeSample(x, c, make([]float64, len(x)))
		check(err, "confidence")
		_, err = CompareTwoGroups(x, x, c)
		check(err, "confidence")
		_, err = ComparePaired(x, x, c)
		check(err, "confidence")
	}
	_, err := DescribeSample(x, 0.95, nil)
	check(err, "work")
	_, err = DescribeSample([]float64{1}, 0.95, nil)
	check(err, "data")
	_, err = ComparePaired(x, x[:3], 0.95)
	check(err, "after")

	for _, values := range [][]float64{{1, 2}, {1, 2, 4}, {3, 3, 3, 3}} {
		s, err := DescribeSample(values, 0.95, make([]float64, len(values)))
		if err != nil {
			t.Fatal(err)
		}
		if s.Kurtosis != nil || (len(values) != 3 && s.Skewness != nil) || (len(values) == 3 && s.Skewness == nil) {
			t.Fatal("shape presence")
		}
		if s.Variance == 0 && (s.StdError != 0 || s.MeanLow != s.Mean || s.MeanHigh != s.Mean) {
			t.Fatal("constant interval")
		}
	}
	constant := []float64{3, 3, 3, 3}
	if _, err := CompareTwoGroups(constant, constant, 0.95); !errors.Is(err, ErrNoValue) {
		t.Fatal("constant groups", err)
	}
	if _, err := ComparePaired(x, x, 0.95); !errors.Is(err, ErrNoValue) {
		t.Fatal("constant differences", err)
	}
}

// Given strict slice updates, when invalid values or count limits occur, then the calls stop with earlier valid values retained.
func TestStreamingSliceErrors(t *testing.T) {
	c := NewRunningCovariance[float64]()
	if err := c.PushSlice([]float64{1}, nil); !errors.Is(err, ErrInvalidInput) || c.Count() != 0 {
		t.Fatal("length", err)
	}
	if err := c.PushSlice([]float64{1, 2}, []float64{3, math.NaN()}); !errors.Is(err, ErrInvalidInput) || c.Count() != 1 {
		t.Fatal("pair", err)
	}
	if err := c.PushSlice(nil, nil); err != nil || c.Count() != 1 {
		t.Fatal("empty", err)
	}
	e, err := NewExponentialMoments(0.5)
	if err != nil {
		t.Fatal(err)
	}
	if err := e.PushSlice([]float64{1, math.Inf(1)}); !errors.Is(err, ErrInvalidInput) || e.Count() != 1 {
		t.Fatal("value", err)
	}
	if err := e.PushSlice(nil); err != nil || e.Count() != 1 {
		t.Fatal("empty", err)
	}
	cf := NewRunningCovariance[float32]()
	cf.n = 1<<24 - 1
	if err := cf.PushSlice([]float32{1}, []float32{2}); !errors.Is(err, ErrInvalidInput) || cf.Count() != 1<<24-1 {
		t.Fatal("count", err)
	}
	ef, err := NewExponentialMoments[float32](0.5)
	if err != nil {
		t.Fatal(err)
	}
	ef.n = 1<<24 - 1
	if err := ef.PushSlice([]float32{1}); !errors.Is(err, ErrInvalidInput) || ef.Count() != 1<<24-1 {
		t.Fatal("count", err)
	}
}

// Given single-precision reference inputs, when the new entry points run, then their results agree with the stored oracle within single-precision accuracy.
func TestLanguageGapsFloat32(t *testing.T) {
	counts := map[string]int{}
	for _, row := range dataRows(t, "t_tests.tsv") {
		x, y, conf := parseList[float32](row[1]), parseList[float32](row[2]), float32(num(row[5]))
		var estimate, low, high float32
		switch row[0] {
		case "t_test_one_sample":
			if num(row[3]) != 0 {
				continue
			}
			s, err := DescribeSample(x, conf, make([]float32, len(x)))
			if err != nil {
				t.Fatal(err)
			}
			estimate, low, high = s.Mean, s.MeanLow, s.MeanHigh
		case "t_test_two_sample":
			if ratioVariances(row[4]) != VariancesWelch {
				continue
			}
			c, err := CompareTwoGroups(x, y, conf)
			if err != nil {
				t.Fatal(err)
			}
			estimate, low, high = c.Difference, c.DifferenceLow, c.DifferenceHigh
		case "t_test_paired":
			c, err := ComparePaired(y, x, conf)
			if err != nil {
				t.Fatal(err)
			}
			estimate, low, high = c.MeanDifference, c.DifferenceLow, c.DifferenceHigh
		default:
			continue
		}
		scale := math.Abs(num(row[11])) + (num(row[14])-num(row[13]))/2
		for i, value := range []float32{estimate, low, high} {
			col := []int{11, 13, 14}[i]
			tNear(t, float64(value), num(row[col]), 5e-5, scale, "float32 interval", row[0])
		}
		counts[row[0]]++
	}
	if len(counts) != 3 {
		t.Fatal("missing float32 cases")
	}
}

// Given single-precision streaming samples, when a slice is pushed, then the state equals individual pushes.
func TestStreamingSliceFloat32(t *testing.T) {
	for _, row := range sRows(t, "cov") {
		x, y := parseList[float32](row[2]), parseList[float32](row[3])
		a, b := NewRunningCovariance[float32](), NewRunningCovariance[float32]()
		if err := a.PushSlice(x, y); err != nil {
			t.Fatal(err)
		}
		for i := range x {
			if err := b.Push(x[i], y[i]); err != nil {
				t.Fatal(err)
			}
		}
		if *a != *b {
			t.Fatal("float32 covariance")
		}
	}
	for _, row := range sRows(t, "ewm") {
		a, err := NewExponentialMoments(float32(num(row[2])))
		if err != nil {
			t.Fatal(err)
		}
		b := *a
		x := parseList[float32](row[3])
		if err := a.PushSlice(x); err != nil {
			t.Fatal(err)
		}
		for _, v := range x {
			if err := b.Push(v); err != nil {
				t.Fatal(err)
			}
		}
		if *a != b {
			t.Fatal("float32 exponential")
		}
	}
}

// Given nonfinite data, when each record is requested, then the error names the invalid argument.
func TestWholeTaskInvalidData(t *testing.T) {
	x := []float64{1, 2, 4, 8}
	var err error
	check := func(err error, name string) {
		t.Helper()
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != name {
			t.Fatalf("want %s, got %v", name, err)
		}
	}
	for _, value := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		bad := []float64{1, value}
		_, err = DescribeSample(bad, 0.95, make([]float64, 2))
		check(err, "data")
		_, err = CompareTwoGroups(bad, x, 0.95)
		check(err, "x")
		_, err = CompareTwoGroups(x, bad, 0.95)
		check(err, "y")
		_, err = ComparePaired(bad, x, 0.95)
		check(err, "before")
		_, err = ComparePaired(x, bad, 0.95)
		check(err, "after")
	}
}
