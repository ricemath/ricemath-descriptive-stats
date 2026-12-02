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
		mwFrequencies(len(x), len(y), frequencies)
		less, greater := mwCDF(frequencies, statistic, T(m*n), total), mwCDF(frequencies, T(m*n)-statistic, T(m*n), total)
		p = selectTails(less, greater, alternative)
	} else {
		variance := T(T(m*n)/12) * T(T(size)+1-tieSum(pooled)/T(T(size)*(T(size)-1)))
		if variance <= 0 {
			return TestResult[T]{}, noValue("the pooled ranks have zero variance")
		}
		p = mwApprox(statistic-T(T(m*n)*0.5), sqrt(variance), alternative, continuity)
	}
	return TestResult[T]{Statistic: statistic, PValue: p}, nil
}

func mwSizes[T Float](m, n, room int, method Method) (int, int, error) {
	maxInt := int(^uint(0) >> 1)
	sizeError := func() (int, int, error) { return 0, 0, invalid("scratch", "required size is not representable") }
	if m > maxInt-n {
		return sizeError()
	}
	size := m + n
	if _, ok := countOf[T](size); !ok {
		return sizeError()
	}
	if err := checkLen("scratch", room, size); err != nil {
		return 0, 0, err
	}
	half := 0
	if method == MethodExact {
		if m > maxInt/n {
			return sizeError()
		}
		half = m*n/2 + 1
		if err := checkLen("scratch", room, half); err != nil {
			return 0, 0, err
		}
	}
	return size, half, nil
}

func mwTotal[T Float](m, n uint64) (T, error) {
	limit := uint64(1) << 51
	if is32[T]() {
		limit = uint64(1) << 22
	}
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

func mwFrequencies[T Float](m, n int, c []T) {
	clear(c)
	c[0] = 1
	for i := 1; i <= m; i++ {
		for k := len(c) - 1; k >= n+i; k-- {
			c[k] -= c[k-n-i]
		}
		for k := i; k < len(c); k++ {
			c[k] += c[k-i]
		}
	}
}

func mwCDF[T Float](c []T, u, product, total T) T {
	reflected := u > T(product*0.5)
	end := u
	if reflected {
		end = product - u - 1
	}
	var s sum[T]
	k := T(0)
	for _, f := range c {
		if k > end {
			break
		}
		s.add(f)
		k++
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
		return min(T(2*min(less, greater)), 1)
	default:
		return min(T(2*min(less, greater)), 1)
	}
}

func mwApprox[T Float](delta, sigma T, alternative Alternative, continuity bool) T {
	c := T(0)
	if continuity {
		c = 0.5
	}
	switch alternative {
	case AlternativeLess:
		return normalSF(-(delta + c) / sigma)
	case AlternativeGreater:
		return normalSF((delta - c) / sigma)
	case AlternativeTwoSided:
		return min(T(2*normalSF((abs(delta)-c)/sigma)), 1)
	default:
		return min(T(2*normalSF((abs(delta)-c)/sigma)), 1)
	}
}
