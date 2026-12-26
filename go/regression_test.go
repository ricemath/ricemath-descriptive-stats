package stats

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

// Replay of tests/data/regression.tsv, histogram.tsv and autocorr.tsv (read in
// place) with the tolerances of the Rust tests tests/regression.rs,
// tests/histogram.rs and tests/autocorr.rs.

func auxNums[T Float](s string) []T {
	if s == "-" {
		return nil
	}
	return parseList[T](strings.ReplaceAll(s, "|", ","))
}

func named(out map[string]float64, name string, v float64) { out[name] = v }

func lineOut[T Float](f LineFit[T]) map[string]float64 {
	o := map[string]float64{}
	for n, v := range map[string]T{
		"slope": f.Slope, "intercept": f.Intercept, "slope_se": f.SlopeSE,
		"intercept_se": f.InterceptSE, "covariance": f.Covariance, "r_squared": f.RSquared,
		"residual_sd": f.ResidualSD, "t_slope": f.TSlope, "p_slope": f.PSlope, "df": f.DF,
	} {
		named(o, n, float64(v))
	}
	return o
}

func qrOut[T Float](s FitSummary[T], c, se []T) map[string]float64 {
	o := map[string]float64{"r_squared": float64(s.RSquared), "residual_sd": float64(s.ResidualSD), "df": float64(s.DF)}
	for i := range c {
		o["c"+strconv.Itoa(i)] = float64(c[i])
		o["se"+strconv.Itoa(i)] = float64(se[i])
	}
	return o
}

func regressionRun[T Float](t *testing.T, fn string, x, y []T, aux string) (map[string]float64, error) {
	t.Helper()
	parts := strings.FieldsFunc(aux, func(r rune) bool { return r == ',' || r == '|' })
	argNum := func(i int) T { return partNum[T](parts, i) }
	switch fn {
	case "linear_fit":
		f, err := LinearFit(x, y)
		return lineOut(f), err
	case "linear_fit_weighted":
		f, err := LinearFitWeighted(x, y, auxNums[T](aux))
		return lineOut(f), err
	case "linear_fit_origin":
		f, err := LinearFitOrigin(x, y)
		return map[string]float64{
			"slope": float64(f.Slope), "slope_se": float64(f.SlopeSE), "r_squared": float64(f.RSquared),
			"residual_sd": float64(f.ResidualSD), "t_slope": float64(f.TSlope), "p_slope": float64(f.PSlope), "df": float64(f.DF),
		}, err
	case "linear_band":
		b, err := LinearBand(x, y, argNum(0), argNum(1))
		return map[string]float64{
			"estimate": float64(b.Estimate), "conf_lower": float64(b.ConfLower), "conf_upper": float64(b.ConfUpper),
			"pred_lower": float64(b.PredLower), "pred_upper": float64(b.PredUpper),
		}, err
	}
	return regressionRunQR(t, fn, x, y, aux)
}

func partNum[T Float](parts []string, i int) T {
	if i < len(parts) {
		return fromF64[T](num(parts[i]))
	}
	return T(math.NaN())
}

func partInt(parts []string, i int) int {
	return mustAtoi(parts[i])
}

// mustAtoi parses a fixture integer and panics on bad text.
func mustAtoi(s string) int {
	v, err := strconv.Atoi(s)
	if err != nil {
		panic(err)
	}
	return v
}

func regressionRunQR[T Float](t *testing.T, fn string, x, y []T, aux string) (map[string]float64, error) {
	t.Helper()
	parts := strings.FieldsFunc(aux, func(r rune) bool { return r == ',' || r == '|' })
	argNum := func(i int) T { return partNum[T](parts, i) }
	argInt := func(i int) int { return partInt(parts, i) }
	switch fn {
	case "poly_fit":
		p := argInt(0) + 1
		c, se := make([]T, p), make([]T, p)
		s, err := PolyFit(x, y, p-1, argNum(1), make([]T, FitWorkLen(len(x), p)), c, se)
		return qrOut(s, c, se), err
	case "multi_fit":
		cols, flat, _ := strings.Cut(aux, "|")
		p := mustAtoi(cols)
		c, se := make([]T, p), make([]T, p)
		s, err := MultiFit(auxNums[T](flat), p, y, make([]T, FitWorkLen(len(y), p)), c, se)
		return qrOut(s, c, se), err
	case "theil_sen":
		f, err := TheilSen(x, y, argNum(0), make([]T, TheilSenWorkLen(len(x))))
		return map[string]float64{
			"slope": float64(f.Slope), "intercept": float64(f.Intercept),
			"slope_lower": float64(f.SlopeLower), "slope_upper": float64(f.SlopeUpper),
		}, err
	case "fit_work_len":
		return map[string]float64{"len": float64(FitWorkLen(argInt(0), argInt(1)))}, nil
	case "theil_sen_work_len":
		return map[string]float64{"len": float64(TheilSenWorkLen(argInt(0)))}, nil
	}
	t.Fatalf("unknown function %s", fn)
	return nil, nil
}

func regressionReplay[T Float](t *testing.T) {
	valid, errs := 0, 0
	for _, f := range dataRows(t, "regression.tsv") {
		x, y := parseList[T](f[1]), parseList[T](f[2])
		got, err := regressionRun(t, f[0], x, y, f[3])
		if f[4] != "-" {
			errs++
			if !errorOK(f[4], err) {
				t.Errorf("%s: want %s, got %v", f[0], f[4], err)
			}
			continue
		}
		valid++
		if err != nil {
			t.Fatalf("%s: %v", f[0], err)
		}
		for _, item := range strings.Split(f[5], ";") {
			q := strings.Split(item, ":")
			v, ok := got[q[0]]
			if !ok {
				t.Fatalf("%s: no output %s", f[0], q[0])
			}
			bound := num(q[3]) * toF64(epsilon[T]()) * num(q[2])
			if !(math.Abs(v-num(q[1])) <= bound) {
				t.Errorf("%s %s: got %v want %s bound %v", f[0], q[0], v, q[1], bound)
			}
		}
	}
	if valid < 34 || errs < 35 {
		t.Errorf("rows replayed: %d valid, %d errors", valid, errs)
	}
}

func TestRegressionReplayF64(t *testing.T) { regressionReplay[float64](t) }
func TestRegressionReplayF32(t *testing.T) { regressionReplay[float32](t) }

func TestRegressionInvalidInput(t *testing.T) {
	x := []float64{1, 2, 3}
	if _, err := LinearFit(x, []float64{1, 2}); !errorOK("InvalidInput:y", err) {
		t.Errorf("length mismatch: %v", err)
	}
	if _, err := LinearFit(x, []float64{2, 2, 2}); !errorOK("NoValue", err) {
		t.Errorf("constant y: %v", err)
	}
	if _, err := LinearBand(x, []float64{1, 2, 4}, 2, 1.5); !errorOK("InvalidInput:level", err) {
		t.Errorf("level: %v", err)
	}
}

func rowsOf(t *testing.T, file, name string) [][]string {
	var out [][]string
	for _, r := range dataRows(t, file) {
		if r[0] == name {
			out = append(out, r)
		}
	}
	return out
}

func closeTo(t *testing.T, got []float64, want string, rel float64, what string) {
	t.Helper()
	w := parseList[float64](want)
	if len(got) != len(w) {
		t.Fatalf("%s: %d values, want %d", what, len(got), len(w))
	}
	for i := 0; i < len(w) && i < len(got); i++ {
		if !(math.Abs(got[i]-w[i]) <= rel*math.Max(math.Abs(w[i]), 1)) {
			t.Errorf("%s[%d]: got %v want %v", what, i, got[i], w[i])
		}
	}
}

func kv(aux, key string) string {
	for _, p := range strings.Split(aux, ";") {
		if k, v, ok := strings.Cut(p, "="); ok && k == key {
			return v
		}
	}
	return ""
}

func to64[T Float](v []T) []float64 {
	o := make([]float64, len(v))
	for i := range v {
		o[i] = float64(v[i])
	}
	return o
}

func histogramReplay[T Float](t *testing.T, rel float64) {
	for _, r := range rowsOf(t, "histogram.tsv", "histogram_counts") {
		d, e := parseList[T](r[1]), parseList[T](kv(r[2], "edges"))
		c := make([]int, len(e)-1)
		in, err := HistogramCounts(d, e, c)
		if err != nil {
			t.Fatal(err)
		}
		got := []float64{}
		for _, v := range append(c, in) {
			got = append(got, float64(v))
		}
		closeTo(t, got, r[3], 0, "counts")
	}
	for _, r := range rowsOf(t, "histogram.tsv", "histogram_density") {
		d, e := parseList[T](r[1]), parseList[T](kv(r[2], "edges"))
		out := make([]T, len(e)-1)
		if err := HistogramDensity(d, e, make([]int, len(e)-1), out); err != nil {
			t.Fatal(err)
		}
		closeTo(t, to64(out), r[3], rel, "density")
	}
}

func histogramEqualReplay[T Float](t *testing.T, rel float64) {
	one := func(a, k string) T { return parseList[T](kv(a, k))[0] }
	for _, r := range rowsOf(t, "histogram.tsv", "histogram_equal_counts") {
		d := parseList[T](r[1])
		bins := mustAtoi(kv(r[2], "bins"))
		c := make([]int, bins)
		in, err := HistogramEqualCounts(d, one(r[2], "lo"), one(r[2], "hi"), bins, c)
		if err != nil {
			t.Fatal(err)
		}
		got := []float64{}
		for _, v := range append(c, in) {
			got = append(got, float64(v))
		}
		closeTo(t, got, r[3], 0, "equal counts")
	}
	for _, r := range rowsOf(t, "histogram.tsv", "histogram_equal_density") {
		d := parseList[T](r[1])
		bins := mustAtoi(kv(r[2], "bins"))
		out := make([]T, bins)
		if err := HistogramEqualDensity(d, one(r[2], "lo"), one(r[2], "hi"), bins, make([]int, bins), out); err != nil {
			t.Fatal(err)
		}
		closeTo(t, to64(out), r[3], rel, "equal density")
		width := (float64(one(r[2], "hi")) - float64(one(r[2], "lo"))) / float64(bins)
		integral := 0.0
		for _, v := range out {
			integral += float64(v) * width
		}
		if math.Abs(integral-1) > 10*rel {
			t.Errorf("integral %v", integral)
		}
	}
}

func histogramWeightedReplay[T Float](t *testing.T, rel float64) {
	for _, r := range rowsOf(t, "histogram.tsv", "histogram_weighted") {
		d, e := parseList[T](r[1]), parseList[T](kv(r[2], "edges"))
		sums := make([]T, len(e)-1)
		tot, err := HistogramWeighted(d, parseList[T](kv(r[2], "weights")), e, sums)
		if err != nil {
			t.Fatal(err)
		}
		closeTo(t, append(to64(sums), float64(tot)), r[3], rel, "weighted")
	}
	for _, r := range rowsOf(t, "histogram.tsv", "histogram_weighted_density") {
		d, e := parseList[T](r[1]), parseList[T](kv(r[2], "edges"))
		out := make([]T, len(e)-1)
		if err := HistogramWeightedDensity(d, parseList[T](kv(r[2], "weights")), e, out); err != nil {
			t.Fatal(err)
		}
		closeTo(t, to64(out), r[3], rel, "weighted density")
	}
}

func histogramRulesReplay[T Float](t *testing.T, rel float64) {
	one := func(a, k string) T { return parseList[T](kv(a, k))[0] }
	scalar := func(name string, f func(d []T, aux string) (T, error)) {
		rows := rowsOf(t, "histogram.tsv", name)
		if len(rows) == 0 {
			t.Errorf("no rows for %s", name)
		}
		for _, r := range rows {
			v, err := f(parseList[T](r[1]), r[2])
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			closeTo(t, []float64{float64(v)}, r[3], rel, name)
		}
	}
	scalar("bin_width_sturges", func(d []T, _ string) (T, error) { return BinWidthSturges(d) })
	scalar("bin_width_scott", func(d []T, _ string) (T, error) { return BinWidthScott(d) })
	scalar("bin_width_freedman_diaconis", func(d []T, _ string) (T, error) { return BinWidthFreedmanDiaconis(d) })
	scalar("bandwidth_scott", func(d []T, _ string) (T, error) { return BandwidthScott(d) })
	scalar("bandwidth_silverman", func(d []T, _ string) (T, error) { return BandwidthSilverman(d) })
	scalar("kde_gaussian", func(d []T, a string) (T, error) { return KDEGaussian(d, one(a, "bandwidth"), one(a, "at")) })
	scalar("kde_gaussian_cdf", func(d []T, a string) (T, error) { return KDEGaussianCDF(d, one(a, "bandwidth"), one(a, "at")) })
}

func histogramAll[T Float](t *testing.T, rel float64) {
	histogramReplay[T](t, rel)
	histogramEqualReplay[T](t, rel)
	histogramWeightedReplay[T](t, rel)
	histogramRulesReplay[T](t, rel)
}

func TestHistogramReplayF64(t *testing.T) { histogramAll[float64](t, 1e-12) }
func TestHistogramReplayF32(t *testing.T) { histogramAll[float32](t, 2e-6) }

func autocorrReplay[T Float](t *testing.T, rel float64) {
	series := map[string]func([]T, int, []T) error{
		"autocovariance_biased": AutocovarianceBiased[T], "autocovariance_unbiased": AutocovarianceUnbiased[T],
		"autocorrelation_biased": AutocorrelationBiased[T], "autocorrelation_unbiased": AutocorrelationUnbiased[T],
	}
	for name, f := range series {
		rows := rowsOf(t, "autocorr.tsv", name)
		if len(rows) != 8 {
			t.Errorf("%s: %d rows", name, len(rows))
		}
		for _, r := range rows {
			lag := mustAtoi(strings.TrimPrefix(r[2], "max_lag="))
			out := make([]T, lag+1)
			if err := f(parseList[T](r[1]), lag, out); err != nil {
				t.Fatal(err)
			}
			closeTo(t, to64(out), r[3], rel, name)
		}
	}
	for _, r := range rowsOf(t, "autocorr.tsv", "ljung_box") {
		lag := mustAtoi(strings.TrimPrefix(r[2], "max_lag="))
		q, err := LjungBox(parseList[T](r[1]), lag)
		if err != nil {
			t.Fatal(err)
		}
		closeTo(t, []float64{float64(q)}, r[3], rel, "ljung_box")
	}
}

func TestAutocorrReplayF64(t *testing.T) { autocorrReplay[float64](t, 1e-12) }
func TestAutocorrReplayF32(t *testing.T) { autocorrReplay[float32](t, 2e-6) }

func TestHistogramAutocorrInvalidInput(t *testing.T) {
	d := []float64{1, 2, 3, 4}
	if _, err := HistogramCounts(d, []float64{0, 2, 1}, make([]int, 2)); !errorOK("InvalidInput:edges", err) {
		t.Errorf("edges: %v", err)
	}
	if _, err := HistogramCounts(d, []float64{0, 5}, nil); !errorOK("InvalidInput:counts", err) {
		t.Errorf("counts: %v", err)
	}
	if _, err := KDEGaussian(d, 0, 1); !errorOK("InvalidInput:bandwidth", err) {
		t.Errorf("bandwidth: %v", err)
	}
	if err := AutocovarianceBiased(d, 4, make([]float64, 5)); !errorOK("InvalidInput:max_lag", err) {
		t.Errorf("max_lag: %v", err)
	}
	if _, err := LjungBox([]float64{2, 2, 2}, 1); !errorOK("NoValue", err) {
		t.Errorf("constant: %v", err)
	}
}
