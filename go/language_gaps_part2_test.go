package stats

import (
	"errors"
	"math"
	"strings"
	"testing"
)

// Given the 25 C operations, when coverage is checked, then each has its existing Go name and no remaining gap.
func TestStreamingPart2Coverage(t *testing.T) {
	coverage := string(repoFile(t, "docs/language-coverage.md"))
	gaps := strings.Split(string(repoFile(t, "tools/language_gaps/go.txt")), "\n")
	readme := docsRead(t, "README.md")
	groups := map[string]map[string]string{
		"running_moments": {
			"kurtosis": "RunningMoments.Kurtosis", "max": "RunningMoments.Max",
			"mean": "RunningMoments.Mean", "merge": "RunningMoments.Merge",
			"min": "RunningMoments.Min", "push": "RunningMoments.Push",
			"push_array": "RunningMoments.PushSlice", "skewness": "RunningMoments.Skewness",
			"standard_deviation": "RunningMoments.StandardDeviation", "standard_error": "RunningMoments.StandardError",
			"variance": "RunningMoments.Variance", "variance_population": "RunningMoments.VariancePopulation",
		},
		"running_sketch": {
			"init": "NewQuantileSketch", "merge": "QuantileSketch.Merge", "push_array": "QuantileSketch.PushSlice",
			"push_array_skipping": "QuantileSketch.PushSliceSkipping", "quantile": "QuantileSketch.Quantile",
		},
		"running_weighted": {
			"count": "RunningWeighted.Count", "init": "NewRunningWeighted", "mean": "RunningWeighted.Mean",
			"merge": "RunningWeighted.Merge", "push": "RunningWeighted.Push", "push_array": "RunningWeighted.PushSlice",
			"sum_of_weights": "RunningWeighted.SumOfWeights", "variance": "RunningWeighted.Variance",
		},
	}
	for group, methods := range groups {
		for suffix, name := range methods {
			function := group + "_" + suffix
			if !strings.Contains(coverage, "| go | "+function+" | the name is "+name+" |") {
				t.Errorf("missing coverage name for %s", function)
			}
			if !strings.Contains(readme, "| `"+function+"` | `"+name+"` |") {
				t.Errorf("missing README name for %s", function)
			}
			for _, gap := range gaps {
				if gap == function {
					t.Errorf("remaining gap %s", function)
				}
			}
		}
	}
}

// Given weighted reference rows, when a slice is pushed, then it matches individual pushes and exact positive-weight counts.
func TestStreamingWeightedSliceReplay(t *testing.T) {
	rows := sRows(t, "weighted")
	if len(rows) == 0 {
		t.Fatal("no weighted replay rows")
	}
	for _, row := range rows {
		xs, ws := parseList[float64](row[2]), parseList[float64](row[3])
		a, b := NewRunningWeighted[float64](), NewRunningWeighted[float64]()
		mustNil(t, a.PushSlice(xs, ws))
		for i := range xs {
			mustNil(t, b.Push(xs[i], ws[i]))
		}
		if *a != *b || a.Count() != uint64(len(xs)) {
			t.Fatal("weighted slice differs", row[1])
		}
	}
}

// Given a weighted slice with invalid input, when pushed, then length errors preserve state and later errors retain earlier valid additions.
func TestStreamingWeightedSliceErrors(t *testing.T) {
	s := NewRunningWeighted[float64]()
	if err := s.PushSlice([]float64{1}, nil); !errors.Is(err, ErrInvalidInput) || s.Count() != 0 {
		t.Fatal("length", err)
	}
	mustNil(t, s.PushSlice(nil, nil))
	for _, pair := range [][2]float64{{math.NaN(), 1}, {math.Inf(1), 1}, {1, 0}, {1, -1}, {1, math.NaN()}, {1, math.Inf(1)}} {
		before := s.Count()
		err := s.PushSlice([]float64{2, pair[0]}, []float64{1, pair[1]})
		if !errors.Is(err, ErrInvalidInput) || s.Count() != before+1 {
			t.Fatalf("pair %v: %v count %d", pair, err, s.Count())
		}
	}
	f := NewRunningWeighted[float32]()
	f.n = 1<<24 - 1
	if err := f.PushSlice([]float32{1}, []float32{1}); !errors.Is(err, ErrInvalidInput) || f.Count() != 1<<24-1 {
		t.Fatal("count limit", err)
	}
}
