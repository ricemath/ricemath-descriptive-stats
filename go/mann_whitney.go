package stats

import (
	"math/bits"
	"slices"
)

// MannWhitney returns unitless U of x (sum of pooled ranks minus m(m+1)/2)
// and an inclusive exact p-value or a tie-corrected normal approximation.
// Scratch needs max(m+n, floor(m*n/2)+1) elements for Exact, m+n otherwise.
// Inputs are unchanged. InvalidInputError checks x, y, scratch, then method
// (ties or inexact null counts). NoValueError means zero pooled-rank variance.
func MannWhitney[T Float](x, y []T, alternative Alternative, method Method, continuity bool, scratch []T) (TestResult[T], error) {
	m, err := checkData("x", x, 1)
	if err != nil {
		return TestResult[T]{}, err
	}
	n, err := checkData("y", y, 1)
	if err != nil {
		return TestResult[T]{}, err
	}
	size, half, err := mwSizes[T](len(x), len(y), len(scratch), method)
	if err != nil {
		return TestResult[T]{}, err
	}
	pooled := scratch[:size]
	copy(pooled, x)
	copy(pooled[len(x):], y)
	slices.SortFunc(pooled, totalCmp[T])
	var total T
	if method == MethodExact {
		for i := 1; i < size; i++ {
			if pooled[i-1] == pooled[i] {
				return TestResult[T]{}, invalid("method", "exact tests require no pooled ties")
			}
		}
		total, err = mwTotal[T](uint64(len(x)), uint64(len(y)))
		if err != nil {
			return TestResult[T]{}, err
		}
	}
	var ranks sum[T]
	for _, v := range x {
		ranks.add(sortedRank(pooled, v))
	}
	statistic := ranks.value() - T(T(m*(m+1))*0.5)
	var p T
	if method == MethodExact {
		frequencies := scratch[:half]
		clear(frequencies)
		frequencies[0] = 1
		for i := 1; i <= len(x); i++ {
			for k := len(frequencies) - 1; k >= len(y)+i; k-- {
				frequencies[k] -= frequencies[k-len(y)-i]
			}
			for k := i; k < len(frequencies); k++ {
				frequencies[k] += frequencies[k-i]
			}
		}
		less, greater := mwCDF(frequencies, statistic, T(m*n), total), mwCDF(frequencies, T(m*n)-statistic, T(m*n), total)
		p = selectTails(less, greater, alternative)
	} else {
		variance := T(T(m*n)/12) * T(T(size)+1-tieSum(pooled)/T(T(size)*(T(size)-1)))
		if variance <= 0 {
			return TestResult[T]{}, noValue("the pooled ranks have zero variance")
		}
		delta, sigma, c := statistic-T(T(m*n)*0.5), sqrt(variance), T(0)
		if continuity {
			c = 0.5
		}
		p = selectTails(normalSF(-(delta+c)/sigma), normalSF((delta-c)/sigma), alternative)
	}
	return TestResult[T]{Statistic: statistic, PValue: p}, nil
}

func mwSizes[T Float](m, n, room int, method Method) (rows, cols int, err error) {
	maxInt := int(^uint(0) >> 1)
	size, half := m+n, 0
	if _, exact := countOf[T](size); m > maxInt-n || !exact {
		return 0, 0, invalid("scratch", "required size is not representable")
	}
	if err := checkLen("scratch", room, size); err != nil {
		return 0, 0, err
	}
	if method == MethodExact {
		if m > maxInt/n {
			return 0, 0, invalid("scratch", "required size is not representable")
		}
		half = m*n/2 + 1
	}
	return size, half, checkLen("scratch", room, half)
}

func mwTotal[T Float](m, n uint64) (T, error) {
	limit := uint64(1 / (2 * float64(epsilon[T]())))
	count := uint64(1)
	for i := uint64(1); i <= m; i++ {
		hi, lo := bits.Mul64(count, n+i)
		// An oversized quotient also exceeds the much smaller exact-count limit.
		if hi >= i {
			return 0, invalid("method", "exact null counts exceed the type's limit")
		}
		count, _ = bits.Div64(hi, lo, i)
		if count > limit {
			return 0, invalid("method", "exact null counts exceed the type's limit")
		}
	}
	return T(count), nil
}

func mwCDF[T Float](c []T, u, product, total T) T {
	reflected := u > T(product*0.5)
	end := u
	if reflected {
		end = product - u - 1
	}
	var s sum[T]
	for k := 0; k < len(c) && T(k) <= end; k++ {
		s.add(c[k])
	}
	if reflected {
		return (total - s.value()) / total
	}
	return s.value() / total
}

func selectTails[T Float](less, greater T, alternative Alternative) T {
	switch alternative {
	case AlternativeLess:
		return less
	case AlternativeGreater:
		return greater
	case AlternativeTwoSided:
	}
	return min(T(2*min(less, greater)), 1)
}
