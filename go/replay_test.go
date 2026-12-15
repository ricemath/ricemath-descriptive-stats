package stats

import (
	"errors"
	"fmt"
	"math"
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
