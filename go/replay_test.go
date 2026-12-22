package stats

import (
	"errors"
	"fmt"
	"math"
	"os/exec"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/descriptive-stats/internal/fixture"
)

// Replay helper: a port of tests/common/mod.rs. A function under test is a
// closure f(x, y, a): x and y are the slices of the row (empty when absent;
// copy x before sorting it), a holds the numeric arguments a1..a5 of the row in
// signature order ("-" is NaN). An option argument is a code: convert it with
// quantileType, bias, tie, alternative, method, zero, flag or count. Rules:
//   - column error: NoValue needs a NoValueError; InvalidInput:<name> needs an
//     InvalidInputError with that name;
//   - route O: |y - o| <= k*eps*scale (scale 0: y must equal o), y is the field
//     named by the column variant;
//   - route X: |y - x| <= k*eps*scale + |x - o| where the row has an x.

type out[T Float] struct {
	kind int // 0 number, 1 slice, 2 test result
	v    T
	vs   []T
	r    TestResult[T]
}

func val[T Float](v T) out[T]             { return out[T]{v: v} }
func tst[T Float](r TestResult[T]) out[T] { return out[T]{kind: 2, r: r} }

func (o out[T]) field(f string) (float64, bool) {
	switch {
	case o.kind == 0 && f == "-":
		return float64(o.v), true
	case o.kind == 2 && f == "statistic":
		return float64(o.r.Statistic), true
	case o.kind == 2 && f == "p_value":
		return float64(o.r.PValue), true
	case o.kind == 1:
		if i, err := strconv.Atoi(f); err == nil && i >= 0 && i < len(o.vs) {
			return float64(o.vs[i]), true
		}
	}
	return 0, false
}

type row struct {
	function, variant, field, errName string
	samples                           []string
	args                              []float64
	o, scale, k, x                    float64
	hasX                              bool
}

// num parses a fixture number; NaN when the text is not a number (every check with NaN fails).
func num(s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		return math.NaN()
	}
	return v
}

func readSamples(t *testing.T) map[string][]float64 {
	t.Helper()
	tab, err := fixture.Read("testdata/fixtures/samples.tsv")
	if err != nil || len(tab.Columns) != 3 {
		t.Fatalf("samples.tsv: %v", err)
	}
	out := map[string][]float64{}
	for _, f := range tab.Rows {
		out[f[0]] = append(out[f[0]], num(f[2]))
	}
	return out
}

func loadRows[T Float](t *testing.T) []row {
	t.Helper()
	name := "values.tsv"
	if is32[T]() {
		name = "values_f32.tsv"
	}
	tab, err := fixture.Read("testdata/fixtures/" + name)
	if err != nil || len(tab.Columns) != 13 {
		t.Fatalf("%s: %v", name, err)
	}
	rows := make([]row, 0, len(tab.Rows))
	for _, f := range tab.Rows {
		r := row{function: f[0], variant: f[1], errName: f[7], o: num(f[8]), scale: num(f[10]), k: num(f[11])}
		names, field, found := strings.Cut(f[1], "/")
		if !found {
			names, field = "-", "-"
		}
		for _, s := range strings.Split(names, "+") {
			if s != "-" {
				r.samples = append(r.samples, s)
			}
		}
		r.field = field
		for _, a := range f[2:7] {
			if a != "-" {
				r.args = append(r.args, num(a))
			}
		}
		if f[12] != "-" {
			r.x, r.hasX = num(f[12]), true
		}
		rows = append(rows, r)
	}
	return rows
}

// code returns the option code of a small whole number.
func code[T Float](t *testing.T, a T) uint32 {
	t.Helper()
	c, err := strconv.ParseUint(strconv.FormatFloat(float64(a), 'f', -1, 64), 10, 32)
	if err != nil || c >= 100 {
		t.Fatalf("not an option code: %v", a)
	}
	return uint32(c)
}

func quantileType[T Float](t *testing.T, a T) QuantileType {
	t.Helper()
	q, ok := QuantileTypeFromNumber(code(t, a))
	if !ok {
		t.Fatalf("quantile type code %v", a)
	}
	return q
}

func bias[T Float](t *testing.T, a T) Bias {
	if code(t, a) == 0 {
		return BiasBiased
	}
	return BiasCorrected
}

func tie[T Float](t *testing.T, a T) TieMethod {
	return TieMethod(min(code(t, a), 4))
}

func alternative[T Float](t *testing.T, a T) Alternative {
	return Alternative(min(code(t, a), 2))
}

func method[T Float](t *testing.T, a T) Method {
	if code(t, a) == 0 {
		return MethodExact
	}
	return MethodAsymptotic
}

func zero[T Float](t *testing.T, a T) ZeroMethod {
	return ZeroMethod(min(code(t, a), 2))
}

func flag[T Float](t *testing.T, a T) bool { return code(t, a) == 1 }

// count returns a contingency-table count (a whole number written in the row).
func count[T Float](t *testing.T, a T) uint64 {
	t.Helper()
	c, err := strconv.ParseUint(strconv.FormatFloat(float64(a), 'f', -1, 64), 10, 64)
	if err != nil {
		t.Fatalf("not a count: %v", a)
	}
	return c
}

// codesCheck is the self-check of the code helpers.
func codesCheck[T Float](t *testing.T) {
	t.Helper()
	if quantileType(t, T(9)) != QuantileTypeType9 || bias(t, T(1)) != BiasCorrected ||
		tie(t, T(3)) != TieMethodDense || alternative(t, T(2)) != AlternativeGreater ||
		method(t, T(0)) != MethodExact || zero(t, T(1)) != ZeroMethodPratt ||
		!flag(t, T(1)) || flag(t, T(0)) || count(t, T(16777215)) != 16777215 {
		t.Fatal("option codes")
	}
}

// within reports err <= bound (false for NaN).
func within(err, bound float64) bool { return err <= bound }

func errorOK(want string, got error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var e *InvalidInputError
		return errors.As(got, &e) && e.Name == name
	}
	var e *NoValueError
	return errors.As(got, &e)
}

// checkValue checks one value row and returns the failure text, if any; worst
// gets the error in units of eps*scale.
func checkValue[T Float](r *row, o out[T], err error, worst *float64) string {
	if err != nil {
		return fmt.Sprintf("expected %e, got the error %v", r.o, err)
	}
	y, ok := o.field(r.field)
	if !ok {
		return fmt.Sprintf("the result has no field %q", r.field)
	}
	unit := toF64(epsilon[T]()) * r.scale
	bound := r.k * unit
	e := math.Abs(y - r.o)
	if unit > 0 {
		*worst = math.Max(*worst, e/unit)
	}
	if !within(e, bound) {
		return fmt.Sprintf("route O: got %e, oracle %e, error %e, bound %e", y, r.o, e, bound)
	}
	if r.hasX && !within(math.Abs(y-r.x), bound+math.Abs(r.x-r.o)) {
		return fmt.Sprintf("route X: got %e, reference %e", y, r.x)
	}
	return ""
}

// failedRows formats the one report of all failed rows.
func failedRows(function string, failures []string) string {
	return fmt.Sprintf("failed rows: %s: %d failed rows:\n%s", function, len(failures), strings.Join(failures, "\n"))
}

type replayFunc[T Float] func(x, y []T, a [5]T) (out[T], error)

func sampleSlice[T Float](samples map[string][]float64, names []string, i int) []T {
	if i >= len(names) {
		return nil
	}
	d := samples[names[i]]
	s := make([]T, len(d))
	for j, v := range d {
		s[j] = fromF64[T](v)
	}
	return s
}

func rowArgs[T Float](r *row) [5]T {
	var args [5]T
	for i := range args {
		args[i] = T(math.NaN())
		if i < len(r.args) {
			args[i] = fromF64[T](r.args[i])
		}
	}
	return args
}

// replayRows runs every row of function through f and returns the row count,
// the error rows, the worst error and the failure texts.
func replayRows[T Float](t *testing.T, function string, f replayFunc[T]) (rows, errorRows int, worst float64, failures []string) {
	t.Helper()
	codesCheck[T](t)
	samples := readSamples(t)
	all := loadRows[T](t)
	for i := range all {
		r := &all[i]
		if r.function != function {
			continue
		}
		rows++
		for _, n := range r.samples {
			if _, ok := samples[n]; !ok && n != "empty" {
				t.Fatalf("%s: unknown sample %s", function, n)
			}
		}
		o, err := f(sampleSlice[T](samples, r.samples, 0), sampleSlice[T](samples, r.samples, 1), rowArgs[T](r))
		at := fmt.Sprintf("%s variant=%s args=%v", function, r.variant, r.args)
		switch {
		case r.errName == "-":
			if why := checkValue(r, o, err, &worst); why != "" {
				failures = append(failures, at+": "+why)
			}
		case !errorOK(r.errName, err):
			errorRows++
			failures = append(failures, fmt.Sprintf("%s: expected %s, got %v", at, r.errName, err))
		default:
			errorRows++
		}
	}
	return rows, errorRows, worst, failures
}

// replay reports all failed rows in one t.Errorf and fails when the function has no row.
func replay[T Float](t *testing.T, function string, f replayFunc[T]) (rows, errorRows int, worst float64) {
	t.Helper()
	rows, errorRows, worst, failures := replayRows(t, function, f)
	if rows == 0 {
		t.Errorf("no rows of %s", function)
	}
	if len(failures) > 0 {
		t.Errorf("%s", failedRows(function, failures))
	}
	t.Logf("replay %s: rows %d, error rows %d, worst error %.3g eps*scale", function, rows, errorRows, worst)
	return rows, errorRows, worst
}

func TestReplayGuard(t *testing.T) {
	// A function that returns o*(1+1e-6) must fail with a report that starts with "failed rows".
	wrong := func(x, y []float64, _ [5]float64) (out[float64], error) {
		r, err := Pearson(x, y)
		return val(r * (1 + 1e-6)), err
	}
	rows, _, _, failures := replayRows(t, "pearson", wrong)
	if rows != 10 || len(failures) == 0 || !strings.HasPrefix(failedRows("pearson", failures), "failed rows") {
		t.Fatalf("the guard did not fail the rows: %d rows, %d failures", rows, len(failures))
	}
	if _, _, _, f := replayRows(t, "pearson", func(x, y []float64, _ [5]float64) (out[float64], error) {
		r, err := Pearson(x, y)
		return val(r), err
	}); len(f) != 0 {
		t.Fatal(f)
	}
	if v, ok := tst(TestResult[float64]{Statistic: 1, PValue: 2}).field("p_value"); !ok || v != 2 {
		t.Fatal("test result field")
	}
	if _, ok := val(1.0).field("p_value"); ok {
		t.Fatal("a number has no p_value field")
	}
	if rows, _, _, _ := replayRows(t, "no_such_function", wrong); rows != 0 {
		t.Fatal("a missing function must have no rows")
	}
}

// freshCall evaluates every function and selects the field named by a fresh row.
func freshCall(t *testing.T, f []string) (float64, error) {
	t.Helper()
	lists := make([][]float64, 3)
	for i := range lists {
		v, err := fixture.Floats(f[i+1], ",")
		if err != nil {
			t.Fatal(err)
		}
		lists[i] = v
	}
	x, y, a := lists[0], lists[1], lists[2]
	n := len(x) + len(y)
	s := make([]float64, n*n+4*n+8)
	pick := func(r TestResult[float64], err error) (float64, error) { return freshPick(f[4], r, err) }
	calls := map[string]func() (float64, error){
		"sort_values": func() (float64, error) {
			err := SortValues(x)
			i, e := strconv.Atoi(f[4])
			if e != nil {
				t.Fatal(e)
			}
			return x[i], err
		},
		"rank": func() (float64, error) {
			v := make([]float64, len(x))
			err := Rank(x, tie(t, a[0]), make([]int, len(x)), v)
			i, e := strconv.Atoi(f[4])
			if e != nil {
				t.Fatal(e)
			}
			return v[i], err
		},
		"median":                        func() (float64, error) { return Median(x) },
		"mean":                          func() (float64, error) { return Mean(x) },
		"variance":                      func() (float64, error) { return Variance(x, bias(t, a[0])) },
		"skewness":                      func() (float64, error) { return Skewness(x, bias(t, a[0])) },
		"kurtosis":                      func() (float64, error) { return Kurtosis(x, bias(t, a[0])) },
		"quantile":                      func() (float64, error) { return Quantile(x, a[0], quantileType(t, a[1])) },
		"quantile_sorted":               func() (float64, error) { return QuantileSorted(x, a[0], quantileType(t, a[1])) },
		"iqr":                           func() (float64, error) { return Iqr(x, quantileType(t, a[0])) },
		"weighted_mean":                 func() (float64, error) { return WeightedMean(x, y) },
		"weighted_variance":             func() (float64, error) { return WeightedVariance(x, y) },
		"weighted_variance_frequency":   func() (float64, error) { return WeightedVarianceFrequency(x, y) },
		"weighted_variance_reliability": func() (float64, error) { return WeightedVarianceReliability(x, y) },
		"weighted_quantile":             func() (float64, error) { return WeightedQuantile(x, y, a[0]) },
		"weighted_quantile_sorted":      func() (float64, error) { return WeightedQuantileSorted(x, y, a[0]) },
		"weighted_median":               func() (float64, error) { return WeightedMedian(x, y) },
		"trimmed_mean":                  func() (float64, error) { return TrimmedMean(x, a[0]) },
		"winsorized_mean":               func() (float64, error) { return WinsorizedMean(x, a[0]) },
		"hodges_lehmann":                func() (float64, error) { return HodgesLehmann(x, s) },
		"hodges_lehmann_shift":          func() (float64, error) { return HodgesLehmannShift(x, y, s) },
		"mad":                           func() (float64, error) { return Mad(x, s) },
		"mad_normal":                    func() (float64, error) { return MadNormal(x, s) },
		"sn":                            func() (float64, error) { return Sn(x, s) },
		"qn":                            func() (float64, error) { return Qn(x, s) },
		"pearson":                       func() (float64, error) { return Pearson(x, y) },
		"spearman":                      func() (float64, error) { return Spearman(x, y, s) },
		"kendall_tau_b":                 func() (float64, error) { return KendallTauB(x, y) },
		"kendall_tau_b_merge":           func() (float64, error) { return KendallTauBMerge(x, y, s) },
		"pearson_test":                  func() (float64, error) { return pick(PearsonTest(x, y, alternative(t, a[0]))) },
		"spearman_test":                 func() (float64, error) { return pick(SpearmanTest(x, y, alternative(t, a[0]), s)) },
		"mann_whitney": func() (float64, error) {
			return pick(MannWhitney(x, y, alternative(t, a[0]), method(t, a[1]), flag(t, a[2]), s))
		},
		"wilcoxon": func() (float64, error) {
			return pick(Wilcoxon(x, zero(t, a[0]), alternative(t, a[1]), method(t, a[2]), flag(t, a[3]), s))
		},
		"fisher_exact":                  func() (float64, error) { return freshFisher(t, f, a) },
		"fisher_conditional_odds_ratio": func() (float64, error) { return freshFisher(t, f, a) },
		"fisher_odds_ratio_interval":    func() (float64, error) { return freshFisher(t, f, a) },
		"MAD_NORMAL":                    func() (float64, error) { return MadNormalConstant, nil },
		"SN_NORMAL":                     func() (float64, error) { return SnNormalConstant, nil },
		"QN_NORMAL":                     func() (float64, error) { return QnNormalConstant, nil },
	}
	call, ok := calls[f[0]]
	if !ok {
		t.Fatalf("unknown fresh function %s", f[0])
	}
	return call()
}

// Given fresh f64 rows, Go agrees with the native Rust result within one ulp.
func TestFreshPointsRustReplay(t *testing.T) {
	text := repoFile(t, "tests/sverif/generated/fresh_points.tsv")
	root, _ := repoRoot()
	rust := freshRust(t, root)
	constants := string(repoFile(t, "src/generated/consts.rs"))
	rows := 0
	for _, line := range strings.Split(string(text), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 9 {
			t.Fatalf("bad fresh row: %s", line)
		}
		key := fmt.Sprintf("fresh_points:%d", rows)
		want := freshExpected(t, f, key, rust, constants)
		got, callErr := freshCall(t, f)
		if callErr != nil || math.IsNaN(got) || got < math.Nextafter(want, math.Inf(-1)) || got > math.Nextafter(want, math.Inf(1)) {
			t.Errorf("%s %s: Go %.17g, Rust %.17g, error %v", key, f[0], got, want, callErr)
		}
		rows++
	}
	if rows < 300 || len(rust) != 0 {
		t.Fatalf("fresh coverage: %d rows, %d unmatched Rust rows", rows, len(rust))
	}
	t.Logf("fresh_points.tsv: %d f64 rows within 1 ulp of Rust", rows)
}

func freshFisher(t *testing.T, f []string, a []float64) (float64, error) {
	t.Helper()
	pick := func(r TestResult[float64], err error) (float64, error) {
		if f[4] == "statistic" {
			return r.Statistic, err
		}
		return r.PValue, err
	}
	table := [2][2]uint64{{count(t, a[0]), count(t, a[1])}, {count(t, a[2]), count(t, a[3])}}
	if f[0] == "fisher_exact" {
		return pick(FisherExact[float64](table, alternative(t, a[4])))
	}
	if f[0] == "fisher_conditional_odds_ratio" {
		return FisherConditionalOddsRatio[float64](table)
	}
	lo, hi, err := FisherOddsRatioInterval(table, a[4], alternative(t, a[5]))
	if f[4] == "lo" {
		return lo, err
	}
	return hi, err
}

func freshRust(t *testing.T, root string) map[string][]string {
	t.Helper()
	cmd := exec.Command("nice", "-n", "10", "cargo", "run", "--offline", "--locked", "-j", "2", "--quiet", "-p", "ricemath-descriptive-stats-wasm", "--example", "fixture_results")
	cmd.Dir = root
	var stderr strings.Builder
	cmd.Stderr = &stderr
	output, err := cmd.Output()
	if err != nil {
		t.Fatalf("Rust reference: %v\n%s", err, stderr.String())
	}
	rust := map[string][]string{}
	for _, line := range strings.Split(string(output), "\n") {
		f := strings.Split(line, "\t")
		if len(f) == 8 && f[1] == "f64" && strings.HasPrefix(f[3], "fresh_points:") {
			if f[6] != "0" {
				t.Fatalf("Rust fresh error: %s", line)
			}
			if _, ok := rust[f[3]]; ok {
				t.Fatalf("duplicate Rust row %s", f[3])
			}
			rust[f[3]] = strings.Split(f[5], ",")
		}
	}
	return rust
}

func freshExpected(t *testing.T, f []string, key string, rust map[string][]string, constants string) float64 {
	t.Helper()
	var err error
	var want float64
	if strings.HasSuffix(f[0], "_NORMAL") {
		_, after, ok := strings.Cut(constants, "pub const "+f[0]+": f64 = ")
		if !ok {
			t.Fatalf("unknown Rust constant %s", f[0])
		}
		value, _, _ := strings.Cut(after, ";")
		want, err = strconv.ParseFloat(strings.ReplaceAll(value, "_", ""), 64)
	} else {
		bits, ok := rust[key]
		if !ok {
			t.Fatalf("missing Rust row %s", key)
		}
		i := 0
		if f[4] == "p_value" || f[4] == "hi" {
			i = 1
		} else if f[4] != "-" && f[4] != "statistic" && f[4] != "lo" {
			i, err = strconv.Atoi(f[4])
		}
		if err != nil || i < 0 || i >= len(bits) {
			t.Fatalf("bad field %v", f)
		}
		var word uint64
		word, err = strconv.ParseUint(bits[i], 16, 64)
		want = math.Float64frombits(word)
		delete(rust, key)
	}
	if err != nil {
		t.Fatal(err)
	}
	return want
}

func freshPick(field string, r TestResult[float64], err error) (float64, error) {
	if field == "statistic" {
		return r.Statistic, err
	}
	return r.PValue, err
}
