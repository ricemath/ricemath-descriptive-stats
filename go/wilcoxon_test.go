package stats

import (
	"io/fs"
	"math"
	"regexp"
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

func TestWilcoxonInputErrors(t *testing.T) {
	for _, c := range []struct {
		data []float64
		z    ZeroMethod
		room int
		want string
	}{
		{nil, ZeroMethodWilcox, 32, "InvalidInput:data"},
		{[]float64{math.NaN()}, ZeroMethodWilcox, 0, "InvalidInput:data"},
		{[]float64{0, 1}, ZeroMethodPratt, 32, "InvalidInput:method"},
		{[]float64{1, -1}, ZeroMethodWilcox, 32, "InvalidInput:method"},
		{[]float64{0, 1}, ZeroMethodPratt, 0, "InvalidInput:scratch"},
		{[]float64{1, 2, 3, 4}, ZeroMethodWilcox, 4, "InvalidInput:scratch"},
		{[]float64{0, 0}, ZeroMethodWilcox, 32, "NoValue"},
	} {
		_, err := Wilcoxon(c.data, c.z, AlternativeLess, MethodExact, false, make([]float64, c.room))
		if !errorOK(c.want, err) {
			t.Errorf("want %s, got %v", c.want, err)
		}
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
	page, err := fs.ReadFile(repoDir(t, "go"), "README.md")
	if err != nil {
		t.Fatal(err)
	}
	omissions := map[string]bool{}
	_, section, _ := strings.Cut(string(page), "### Forms with uncertainty that are not in this language yet\n")
	section, _, _ = strings.Cut(section, "\n## ")
	for _, row := range strings.Split(section, "\n") {
		cells := strings.Split(row, "|")
		if len(cells) != 4 {
			continue
		}
		name := strings.Trim(strings.TrimSpace(cells[1]), "`")
		if name == "Name" || name == "---" {
			continue
		}
		base := strings.TrimSuffix(strings.TrimSuffix(name, "_u"), "_propagate")
		if base == name || ports[base] == nil || ports[name] != nil || strings.TrimSpace(cells[2]) == "" {
			t.Fatalf("invalid uncertainty omission: %s", row)
		}
		omissions[name] = true
	}
	pattern := regexp.MustCompile(`(?m)^pub fn ([a-z_]+)`)
	for _, module := range []string{"correlation", "fisher", "location", "mann_whitney", "moments", "order", "quantile", "scale", "wilcoxon"} {
		data, err := fs.ReadFile(repoDir(t, "src"), module+".rs")
		if err != nil {
			t.Fatal(err)
		}
		text, _, _ := strings.Cut(string(data), "#[cfg(test)]")
		for _, match := range pattern.FindAllStringSubmatch(text, -1) {
			if ports[match[1]] == nil && !omissions[match[1]] {
				t.Errorf("missing Go port: %s", match[1])
			}
			delete(ports, match[1])
		}
	}
	for name := range ports {
		t.Errorf("port absent from Rust: %s", name)
	}
}
