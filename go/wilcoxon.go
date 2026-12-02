package stats

import "slices"

// Wilcoxon returns unitless T+ (positive absolute-rank sum) and a p-value.
// Wilcox drops zeros, Pratt ranks but omits them, Zsplit halves their ranks.
// Exact uses coefficients of product(1+q^i); Asymptotic uses a tie-corrected
// normal variance. Continuity affects only Asymptotic. Data is unchanged.
// InvalidInputError checks data (nonempty, finite, exactly countable), scratch
// (at least n and, for Exact, floor(r*(r+1)/4)+1), then method (Exact requires
// distinct nonzero magnitudes and r below the mantissa digits). NoValueError
// means no nonzero Wilcox differences or zero normal variance.
func Wilcoxon[T Float](data []T, zero ZeroMethod, alternative Alternative, method Method, continuity bool, scratch []T) (TestResult[T], error) {
	if _, err := checkData("data", data, 1); err != nil {
		return TestResult[T]{}, err
	}
	if err := checkLen("scratch", len(scratch), len(data)); err != nil {
		return TestResult[T]{}, err
	}
	zeros := 0
	for _, v := range data {
		if v == 0 {
			zeros++
		}
	}
	r := len(data)
	if zero == ZeroMethodWilcox {
		r -= zeros
	}
	needed, err := wxSize(r, method)
	if err != nil {
		return TestResult[T]{}, err
	}
	if err = checkLen("scratch", len(scratch), needed); err != nil {
		return TestResult[T]{}, err
	}
	if r == 0 {
		return TestResult[T]{}, noValue("no nonzero differences")
	}
	ranks := scratch[:r]
	i := 0
	for _, v := range data {
		if zero != ZeroMethodWilcox || v != 0 {
			ranks[i] = abs(v)
			i++
		}
	}
	slices.SortFunc(ranks, totalCmp[T])
	if method == MethodExact && !wxExactAllowed(ranks) {
		return TestResult[T]{}, invalid("method", "exact requires distinct nonzero ranks and an exact count")
	}
	statistic := wxStatistic(data, ranks, zero)
	var p T
	if method == MethodExact {
		p = wxExact(statistic, r, alternative, scratch[:needed])
	} else {
		ranked, _ := countOf[T](r)
		n0 := T(0)
		tied := ranks
		if zero == ZeroMethodPratt {
			n0, _ = countOf[T](zeros)
			tied = ranks[zeros:]
		}
		p, err = wxApproximate(statistic, ranked, n0, tieSum(tied), alternative, continuity)
		if err != nil {
			return TestResult[T]{}, err
		}
	}
	return TestResult[T]{Statistic: statistic, PValue: p}, nil
}

func wxSize(r int, method Method) (int, error) {
	if method != MethodExact {
		return r, nil
	}
	maxInt := int(^uint(0) >> 1)
	if r == maxInt || r > maxInt/(r+1) {
		return 0, invalid("scratch", "required length overflows")
	}
	return r*(r+1)/4 + 1, nil
}

func wxExactAllowed[T Float](ranks []T) bool {
	digits := 53
	if is32[T]() {
		digits = 24
	}
	if len(ranks) >= digits || ranks[0] == 0 {
		return false
	}
	for i := 1; i < len(ranks); i++ {
		if ranks[i-1] == ranks[i] {
			return false
		}
	}
	return true
}

func wxExact[T Float](statistic T, r int, alternative Alternative, frequencies []T) T {
	clear(frequencies)
	frequencies[0] = 1
	total := T(1)
	for i := 1; i <= r; i++ {
		for k := len(frequencies) - 1; k >= i; k-- {
			frequencies[k] += frequencies[k-i]
		}
		total *= 2
	}
	count, _ := countOf[T](r)
	rankSum := T(count*T(count+1)) * 0.5
	less := wxCDF(statistic, rankSum, total, frequencies)
	greater := wxCDF(rankSum-statistic, rankSum, total, frequencies)
	return selectTails(less, greater, alternative)
}

func wxCDF[T Float](limit, rankSum, total T, frequencies []T) T {
	complement := limit > T(rankSum*0.5)
	cutoff := limit
	if complement {
		cutoff = rankSum - limit - 1
	}
	var s sum[T]
	k := T(0)
	for _, frequency := range frequencies {
		if k > cutoff {
			break
		}
		s.add(frequency)
		k++
	}
	probability := s.value() / total
	if complement {
		return 1 - probability
	}
	return probability
}

func wxApproximate[T Float](statistic, r, n0, ties T, alternative Alternative, continuity bool) (T, error) {
	mean := (T(r*T(r+1)) - T(n0*T(n0+1))) / 4
	variance := (T(T(r*T(r+1))*T(T(2*r)+1))-T(T(n0*T(n0+1))*T(T(2*n0)+1)))/24 - ties/48
	if variance <= 0 {
		return 0, noValue("normal variance is zero")
	}
	sigma, c := sqrt(variance), T(0)
	if continuity {
		c = 0.5
	}
	delta := statistic - mean
	switch alternative {
	case AlternativeLess:
		return normalSF(-(delta + c) / sigma), nil
	case AlternativeGreater:
		return normalSF((delta - c) / sigma), nil
	case AlternativeTwoSided:
	}
	return min(T(2*normalSF((abs(delta)-c)/sigma)), 1), nil
}

func wxStatistic[T Float](data, ranks []T, zero ZeroMethod) T {
	var positive sum[T]
	for _, v := range data {
		if v > 0 {
			positive.add(sortedRank(ranks, abs(v)))
		} else if v == 0 && zero == ZeroMethodZsplit {
			positive.add(sortedRank(ranks, T(0)) * 0.5)
		}
	}
	return positive.value()
}
