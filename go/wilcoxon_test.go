package stats

import (
	"errors"
	"io/fs"
	"math"
	"os"
	"regexp"
	"slices"
	"strings"
	"testing"
)

func wxReplay[T Float](t *testing.T) {
	replayAll(t, "wilcoxon", func(x, _ []T, a [5]T) (out[T], error) {
		r, e := Wilcoxon(x, zero(t, a[0]), alternative(t, a[1]), method(t, a[2]), flag(t, a[3]), make([]T, len(x)+len(x)*(len(x)+1)/4+1))
		return tst(r), e
	}, 369, 69)
}

func TestWilcoxonReplay(t *testing.T) {
	t.Run("f64", wxReplay[float64])
	t.Run("f32", wxReplay[float32])
}

func wxRun(t *testing.T, data []float64, z ZeroMethod, a Alternative, m Method, c bool) TestResult[float64] {
	t.Helper()
	r, e := Wilcoxon(data, z, a, m, c, make([]float64, len(data)+len(data)*(len(data)+1)/4+1))
	if e != nil {
		t.Fatal(e)
	}
	return r
}

func wxClose(t *testing.T, a, b float64) {
	t.Helper()
	if math.Abs(a-b) > 1e-14*max(math.Abs(a), math.Abs(b)) {
		t.Errorf("%g != %g", a, b)
	}
}

func TestWilcoxonNegationAndScale(t *testing.T) {
	data := []float64{0.5, -1.25, 2, 3.5, -0.75, 4}
	neg, scaled := slices.Clone(data), slices.Clone(data)
	for i, v := range data {
		neg[i] = -v
		scaled[i] = v * 7
	}
	for _, m := range []Method{MethodExact, MethodAsymptotic} {
		for _, c := range []bool{false, true} {
			for _, z := range []ZeroMethod{ZeroMethodWilcox, ZeroMethodPratt, ZeroMethodZsplit} {
				for _, pair := range [][2]Alternative{{AlternativeLess, AlternativeGreater}, {AlternativeGreater, AlternativeLess}, {AlternativeTwoSided, AlternativeTwoSided}} {
					r := wxRun(t, data, z, pair[0], m, c)
					n := wxRun(t, neg, z, pair[1], m, c)
					s := wxRun(t, scaled, z, pair[0], m, c)
					wxClose(t, n.Statistic, 21-r.Statistic)
					wxClose(t, n.PValue, r.PValue)
					wxClose(t, s.Statistic, r.Statistic)
					wxClose(t, s.PValue, r.PValue)
				}
			}
		}
	}
}

func TestWilcoxonExactTailAndSymmetricTies(t *testing.T) {
	wxClose(t, wxRun(t, []float64{1, 2, 3}, ZeroMethodWilcox, AlternativeGreater, MethodExact, false).PValue, 1.0/8)
	wxClose(t, wxRun(t, []float64{-3, -1, 1, 3}, ZeroMethodWilcox, AlternativeTwoSided, MethodAsymptotic, false).PValue, 1)
}

func TestWilcoxonInputErrors(t *testing.T) {
	for _, c := range []struct {
		data []float64
		z    ZeroMethod
		room int
		name string
	}{
		{nil, ZeroMethodWilcox, 32, "data"},
		{[]float64{math.NaN()}, ZeroMethodWilcox, 0, "data"},
		{[]float64{0, 1}, ZeroMethodPratt, 32, "method"},
		{[]float64{1, -1}, ZeroMethodWilcox, 32, "method"},
		{[]float64{0, 1}, ZeroMethodPratt, 0, "scratch"},
		{[]float64{1, 2, 3, 4}, ZeroMethodWilcox, 4, "scratch"},
	} {
		_, err := Wilcoxon(c.data, c.z, AlternativeLess, MethodExact, false, make([]float64, c.room))
		wantInvalid(t, err, c.name)
	}
	for _, z := range []ZeroMethod{ZeroMethodWilcox, ZeroMethodPratt} {
		_, err := Wilcoxon([]float64{0, 0}, z, AlternativeLess, MethodAsymptotic, false, make([]float64, 2))
		var e *NoValueError
		if !errors.As(err, &e) {
			t.Errorf("zero variance: %v", err)
		}
	}
	_, zeroErr := Wilcoxon([]float64{0, 0}, ZeroMethodWilcox, AlternativeLess, MethodExact, false, make([]float64, 2))
	var noResult *NoValueError
	if !errors.As(zeroErr, &noResult) {
		t.Errorf("exact all-zero differences: %v", zeroErr)
	}
	data := make([]float32, 24)
	for i := range data {
		data[i] = float32(i + 1)
	}
	_, err := Wilcoxon(data, ZeroMethodWilcox, AlternativeLess, MethodExact, false, make([]float32, 151))
	wantInvalid(t, err, "method")
}

func TestWilcoxonExactDistributionMatchesSignEnumeration(t *testing.T) {
	sums := make([]int, 64)
	for mask := range sums {
		for i := range 6 {
			if mask&(1<<i) != 0 {
				sums[mask] += i + 1
			}
		}
	}
	for mask, stat := range sums {
		data := make([]float64, 6)
		for i := range data {
			data[i] = -float64(i + 1)
			if mask&(1<<i) != 0 {
				data[i] = -data[i]
			}
		}
		less := 0
		for _, s := range sums {
			if s <= stat {
				less++
			}
		}
		wxClose(t, wxRun(t, data, ZeroMethodWilcox, AlternativeLess, MethodExact, false).PValue, float64(less)/64)
	}
}

func TestWilcoxonScratchSuffixIsPreserved(t *testing.T) {
	data := []float64{3, 1, -2}
	room := []float64{99, 99, 99, 99, 99}
	if _, err := Wilcoxon(data, ZeroMethodWilcox, AlternativeLess, MethodExact, false, room); err != nil {
		t.Fatal(err)
	}
	if room[4] != 99 || !slices.Equal(data, []float64{3, 1, -2}) {
		t.Error("caller storage changed")
	}
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"pearson_test": PearsonTest[float64], "spearman_test": SpearmanTest[float64], "pearson": Pearson[float64], "spearman": Spearman[float64],
		"kendall_tau_b": KendallTauB[float64], "kendall_tau_b_merge": KendallTauBMerge[float64],
		"fisher_exact": FisherExact[float64], "fisher_conditional_odds_ratio": FisherConditionalOddsRatio[float64], "fisher_odds_ratio_interval": FisherOddsRatioInterval[float64],
		"trimmed_mean": TrimmedMean[float64], "winsorized_mean": WinsorizedMean[float64], "hodges_lehmann": HodgesLehmann[float64], "hodges_lehmann_shift": HodgesLehmannShift[float64],
		"mann_whitney": MannWhitney[float64], "mean": Mean[float64], "variance": Variance[float64], "skewness": Skewness[float64], "kurtosis": Kurtosis[float64],
		"weighted_mean": WeightedMean[float64], "weighted_variance": WeightedVariance[float64], "weighted_variance_frequency": WeightedVarianceFrequency[float64], "weighted_variance_reliability": WeightedVarianceReliability[float64],
		"sort_values": SortValues[float64], "median": Median[float64], "rank": Rank[float64], "quantile": Quantile[float64], "quantile_sorted": QuantileSorted[float64], "iqr": Iqr[float64],
		"weighted_quantile": WeightedQuantile[float64], "weighted_quantile_sorted": WeightedQuantileSorted[float64], "weighted_median": WeightedMedian[float64],
		"mad": Mad[float64], "mad_normal": MadNormal[float64], "sn": Sn[float64], "qn": Qn[float64], "wilcoxon": Wilcoxon[float64],
	}
	names := map[string]bool{}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"correlation", "fisher", "location", "mann_whitney", "moments", "order", "quantile", "scale", "wilcoxon"} {
		data, err := fs.ReadFile(os.DirFS("../src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		text, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			names[match[1]] = true
			if ports[match[1]] == nil {
				t.Errorf("missing Go port: %s", match[1])
			}
		}
	}
	for name := range ports {
		if !names[name] {
			t.Errorf("port absent from Rust: %s", name)
		}
	}
	if len(ports) != 36 || len(names) != 36 {
		t.Errorf("public functions: Go %d Rust %d", len(ports), len(names))
	}
}
