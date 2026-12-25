package stats

import (
	"math"
	"sort"
)

// AdjustMethod selects the multiple-testing correction of PAdjust and Reject.
type AdjustMethod int

const (
	// AdjustBonferroni is min(1, m p); it controls the family-wise error rate.
	AdjustBonferroni AdjustMethod = iota + 1
	// AdjustSidak is 1-(1-p)^m; it is exact for independent tests.
	AdjustSidak
	// AdjustHolm is the Holm step-down rule.
	AdjustHolm
	// AdjustHolmSidak is Holm with Sidak thresholds.
	AdjustHolmSidak
	// AdjustHochberg is the Hochberg step-up rule.
	AdjustHochberg
	// AdjustBenjaminiHochberg controls the false discovery rate under independence or positive dependence.
	AdjustBenjaminiHochberg
	// AdjustBenjaminiYekutieli controls the false discovery rate under any dependence.
	AdjustBenjaminiYekutieli
)

func checkP[T Float](p []T) error {
	if len(p) == 0 {
		return invalid("p", "has too few values")
	}
	for _, v := range p {
		if !isFinite(v) || v < 0 || v > 1 {
			return invalid("p", "must be finite, at least 0 and at most 1")
		}
	}
	return nil
}

func harmonic(m int) float64 {
	s := 0.0
	for i := 1; i <= m; i++ {
		s += 1 / float64(i)
	}
	return s
}

// sortIndices returns the indices of p in ascending order; ties keep their input order.
func sortIndices[T Float](p []T) []int {
	idx := make([]int, len(p))
	for i := range idx {
		idx[i] = i
	}
	sort.SliceStable(idx, func(a, b int) bool { return totalCmp(p[idx[a]], p[idx[b]]) < 0 })
	return idx
}

func rawAdjusted(method AdjustMethod, m, j, pv, cm float64) float64 {
	capped := func(v float64) float64 { return math.Min(v, 1) }
	switch method {
	case AdjustBonferroni:
		return capped(m * pv)
	case AdjustSidak:
		return capped(-math.Expm1(m * math.Log1p(-pv)))
	case AdjustHolm, AdjustHochberg:
		return capped((m - j + 1) * pv)
	case AdjustHolmSidak:
		return capped(-math.Expm1((m - j + 1) * math.Log1p(-pv)))
	case AdjustBenjaminiHochberg:
		return capped(m * pv / j)
	case AdjustBenjaminiYekutieli:
		return capped(m * cm * pv / j)
	}
	return capped(m * cm * pv / j)
}

// PAdjust returns the adjusted p-values in the order of the input. Holm-type values are
// running maxima over the sorted p-values (step-down); Hochberg and the Benjamini rules take
// running minima from the largest p-value (step-up). Each value is cut at 1 and equal
// p-values get equal values. The formulas run in float64. p and the result are
// probabilities with no unit. InvalidInputError names p for an empty slice or a value that
// is NaN, infinite or outside [0,1], and method for an unknown method.
func PAdjust[T Float](p []T, method AdjustMethod) ([]T, error) {
	if err := checkP(p); err != nil {
		return nil, err
	}
	if method < AdjustBonferroni || method > AdjustBenjaminiYekutieli {
		return nil, invalid("method", "is not a known method")
	}
	m := len(p)
	idx := sortIndices(p)
	mf := float64(m)
	cm := 1.0
	if method == AdjustBenjaminiYekutieli {
		cm = harmonic(m)
	}
	out := make([]T, m)
	switch method {
	case AdjustHolm, AdjustHolmSidak:
		running := 0.0
		for i, k := range idx {
			running = math.Max(running, rawAdjusted(method, mf, float64(i+1), toF64(p[k]), cm))
			out[k] = fromF64[T](running)
		}
	case AdjustHochberg, AdjustBenjaminiHochberg, AdjustBenjaminiYekutieli:
		running := 1.0
		for i := m - 1; i >= 0; i-- {
			k := idx[i]
			running = math.Min(running, rawAdjusted(method, mf, float64(i+1), toF64(p[k]), cm))
			out[k] = fromF64[T](running)
		}
	case AdjustBonferroni, AdjustSidak:
		for k := range p {
			out[k] = fromF64[T](rawAdjusted(method, mf, 1, toF64(p[k]), cm))
		}
	}
	return out, nil
}

// Reject applies the step rule of the method at level alpha. It returns a flag per test (true
// for a rejected test, in the order of the input) and the number of rejections. It uses the
// p-values directly. InvalidInputError names p as PAdjust does, alpha when it is not finite
// or not in (0,1), and method for an unknown method.
func Reject[T Float](p []T, alpha T, method AdjustMethod) ([]bool, int, error) {
	if err := checkP(p); err != nil {
		return nil, 0, err
	}
	if !isFinite(alpha) || alpha <= 0 || alpha >= 1 {
		return nil, 0, invalid("alpha", "must be above 0 and below 1")
	}
	if method < AdjustBonferroni || method > AdjustBenjaminiYekutieli {
		return nil, 0, invalid("method", "is not a known method")
	}
	a := toF64(alpha)
	m := len(p)
	idx := sortIndices(p)
	mf := float64(m)
	threshold := func(k int) float64 {
		kf := float64(k)
		switch method {
		case AdjustBonferroni:
			return a / mf
		case AdjustSidak:
			return -math.Expm1(math.Log1p(-a) / mf)
		case AdjustHolmSidak:
			return -math.Expm1(math.Log1p(-a) / (mf + 1 - kf))
		case AdjustHolm, AdjustHochberg:
			return a / (mf + 1 - kf)
		case AdjustBenjaminiHochberg:
			return kf * a / mf
		case AdjustBenjaminiYekutieli:
			return kf * a / (mf * harmonic(m))
		}
		return kf * a / (mf * harmonic(m))
	}
	stepDown := method == AdjustHolm || method == AdjustHolmSidak
	count := 0
	for k := 1; k <= m; k++ {
		if toF64(p[idx[k-1]]) <= threshold(k) {
			count = k
		} else if stepDown {
			break
		}
	}
	flags := make([]bool, m)
	for r, k := range idx {
		flags[k] = r < count
	}
	return flags, count, nil
}
