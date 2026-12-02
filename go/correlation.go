package stats

import (
	"math"
	"math/bits"
	"slices"
)

// PearsonTest returns Pearson's r (unitless) and its Student-t p-value with n-2
// degrees of freedom: t = r sqrt((n-2)/(1-r^2)). Requires equal lengths and at
// least three finite values per input. Greater tests positive association, Less
// negative. Errors: InvalidInput for x, then y; NoValue as in Pearson.
func PearsonTest[T Float](x, y []T, alternative Alternative) (TestResult[T], error) {
	n, err := checkData("x", x, 3)
	if err != nil {
		return TestResult[T]{}, err
	}
	r, err := Pearson(x, y)
	if err != nil {
		return TestResult[T]{}, err
	}
	return correlationTest(r, n, alternative)
}

// SpearmanTest returns Spearman's rho (unitless) and its asymptotic Student-t
// p-value with n-2 degrees of freedom, from tie-averaged ranks. Needs 3*len(x)
// scratch elements. Errors: InvalidInput for x, y, then scratch; NoValue as in Spearman.
func SpearmanTest[T Float](x, y []T, alternative Alternative, scratch []T) (TestResult[T], error) {
	n, err := checkData("x", x, 3)
	if err != nil {
		return TestResult[T]{}, err
	}
	r, err := Spearman(x, y, scratch)
	if err != nil {
		return TestResult[T]{}, err
	}
	return correlationTest(r, n, alternative)
}

func correlationTest[T Float](r, n T, alternative Alternative) (TestResult[T], error) {
	// The beta tail is evaluated in float64 also for float32.
	r64, a := float64(r), (float64(n)-2)*0.5
	w := (1 - r64) * (1 + r64)
	var two float64
	var err error
	switch {
	case w == 0:
		two = 0
	case r64 == 0:
		two = 1
	case w > a/(a+0.5):
		var low float64
		low, err = betaLower(0.5, a, r64*r64)
		two = 1 - low
	default:
		two, err = betaLower(a, 0.5, w)
	}
	if err != nil {
		return TestResult[T]{}, err
	}
	small := two * 0.5
	p := small
	switch {
	case alternative == AlternativeTwoSided:
		p = two
	case alternative == AlternativeGreater && r64 < 0, alternative == AlternativeLess && r64 > 0:
		p = 1 - small
	}
	pv, err := finiteValue(T(min(max(p, 0), 1)))
	if err != nil {
		return TestResult[T]{}, err
	}
	return TestResult[T]{Statistic: r, PValue: pv}, nil
}

// betaLower evaluates the regularized incomplete beta by the modified Lentz fraction.
func betaLower(a, b, x float64) (float64, error) {
	tiny := 0x1p-1022 / 0x1p-52
	protect := func(v float64) float64 {
		if math.Abs(v) < tiny {
			return math.Copysign(tiny, v)
		}
		return v
	}
	c, d := 1.0, 1/protect(1-(a+b)*x/(a+1))
	h := d
	for i := 1; i <= 10000; i++ {
		m := float64(i)
		twice := 2 * m
		even := m * (b - m) * x / ((a + twice - 1) * (a + twice))
		odd := -(a + m) * (a + b + m) * x / ((a + twice) * (a + twice + 1))
		for _, numerator := range [2]float64{even, odd} {
			d = 1 / protect(1+float64(numerator*d))
			c = protect(1 + numerator/c)
			h *= d * c
		}
		if math.Abs(d*c-1) <= 4*0x1p-52 {
			lg := lnGamma(a+b) - lnGamma(a) - lnGamma(b) + float64(a*ln(x)) + float64(b*ln(1-x))
			return finiteValue(exp(lg) * h / a)
		}
	}
	return 0, noValue("incomplete beta did not converge")
}

// Pearson returns r = sum(dx dy) / (sqrt(sum dx^2) sqrt(sum dy^2)) (unitless),
// with corrected two-pass means, clamped to [-1, 1]. Requires equal lengths and
// at least two finite values per input. Errors: InvalidInput for x, then y;
// NoValue for zero variance or a nonfinite result.
func Pearson[T Float](x, y []T) (T, error) {
	n, err := checkPair(x, y)
	if err != nil {
		return 0, err
	}
	mx, my := center(x, n), center(y, n)
	var cross, xx, yy sum[T]
	for i, a := range x {
		dx, dy := a-mx, y[i]-my
		cross.add(T(dx * dy))
		xx.add(T(dx * dx))
		yy.add(T(dy * dy))
	}
	sxy, sxx, syy := cross.value(), xx.value(), yy.value()
	if sxx == 0 || syy == 0 {
		return 0, noValue("zero variance")
	}
	// Equal factors simplify exactly, preserving unit correlation of identical ranks.
	den := sxx
	if sxx != syy {
		den = T(sqrt(sxx) * sqrt(syy))
	}
	return bounded(sxy / den)
}

func checkPair[T Float](x, y []T) (T, error) {
	n, err := checkData("x", x, 2)
	if err != nil {
		return 0, err
	}
	if len(y) != len(x) {
		return 0, invalid("y", "must have the same length as x")
	}
	if _, err = checkData("y", y, 2); err != nil {
		return 0, err
	}
	return n, nil
}

func center[T Float](data []T, n T) T {
	var s, corr sum[T]
	for _, v := range data {
		s.add(v)
	}
	mean := s.value() / n
	for _, v := range data {
		corr.add(v - mean)
	}
	return mean + corr.value()/n
}

func bounded[T Float](r T) (T, error) {
	// Check before clamping: a NaN must not become a finite endpoint.
	r, err := finiteValue(r)
	if err != nil {
		return 0, err
	}
	return finiteValue(min(max(r, -1), 1))
}

// Spearman returns Spearman's rho (unitless): Pearson's r of tie-averaged ranks.
// Needs 3*len(x) scratch elements; the inputs stay unchanged. Errors:
// InvalidInput for x, y, then scratch; NoValue for constant ranks.
func Spearman[T Float](x, y []T, scratch []T) (T, error) {
	if _, err := checkPair(x, y); err != nil {
		return 0, err
	}
	n := len(x)
	if err := checkLen("scratch", len(scratch), 3*n); err != nil {
		return 0, err
	}
	sorted, rx, ry := scratch[:n], scratch[n:2*n], scratch[2*n:3*n]
	for _, p := range [2]struct{ in, ranks []T }{{x, rx}, {y, ry}} {
		copy(sorted, p.in)
		slices.SortFunc(sorted, totalCmp[T])
		for i, v := range p.in {
			p.ranks[i] = sortedRank(sorted, v)
		}
	}
	return Pearson(rx, ry)
}

// pairCount returns n(n-1)/2 as T, or an InvalidInput error named x.
func pairCount[T Float](n int) (T, error) {
	a, b := uint64(n)/2, uint64(n-1)
	if n%2 != 0 {
		a, b = uint64(n), uint64(n-1)/2
	}
	hi, lo := bits.Mul64(a, b)
	if v, ok := countOf[T](lo); hi == 0 && ok {
		return v, nil
	}
	return 0, invalid("x", "pair count is not exact in this type")
}

// KendallTauB returns tau_b = (nc - nd) / (sqrt(n0 - n1) sqrt(n0 - n2)) (unitless):
// nc, nd count concordant and discordant pairs, n1, n2 tied pairs in x and y,
// n0 = n(n-1)/2. Quadratic time. Errors: InvalidInput for x, y, then an inexact
// pair count (named x); NoValue when all pairs are tied in an input.
func KendallTauB[T Float](x, y []T) (T, error) {
	if _, err := checkPair(x, y); err != nil {
		return 0, err
	}
	pairs, err := pairCount[T](len(x))
	if err != nil {
		return 0, err
	}
	var nc, nd, n1, n2 T
	for i, xi := range x {
		for j := i + 1; j < len(x); j++ {
			xj, yi, yj := x[j], y[i], y[j]
			if xi == xj {
				n1++
			}
			if yi == yj {
				n2++
			}
			if xi != xj && yi != yj {
				if (xi < xj) == (yi < yj) {
					nc++
				} else {
					nd++
				}
			}
		}
	}
	return kendallRatio(nc-nd, pairs-n1, pairs-n2)
}

func kendallRatio[T Float](numerator, fx, fy T) (T, error) {
	if fx == 0 || fy == 0 {
		return 0, noValue("all pairs tied in an input")
	}
	den := fx
	if fx != fy {
		den = T(sqrt(fx) * sqrt(fy))
	}
	return bounded(numerator / den)
}

// KendallTauBMerge returns Kendall's tau_b (unitless) in O(n log n) by pair heapsort
// and merge-sort inversion counting. Signed zeros are ties. Uses the first
// 3*len(x) scratch elements. Errors: InvalidInput for x, y, an inexact pair
// count (x), then scratch; NoValue when all pairs are tied in an input.
func KendallTauBMerge[T Float](x, y []T, scratch []T) (T, error) {
	if _, err := checkPair(x, y); err != nil {
		return 0, err
	}
	n := len(x)
	pairs, err := pairCount[T](n)
	if err != nil {
		return 0, err
	}
	if err = checkLen("scratch", len(scratch), 3*n); err != nil {
		return 0, err
	}
	sx, sy, buffer := scratch[:n], scratch[n:2*n], scratch[2*n:3*n]
	copy(sx, x)
	copy(sy, y)
	pairSort(sx, sy)
	n1 := tiedPairs(sx, nil)
	n3 := tiedPairs(sx, sy)
	nd := mergeInversions(sy, buffer)
	n2 := tiedPairs(sy, nil)
	return kendallRatio(pairs-n1-n2+n3-T(2*nd), pairs-n1, pairs-n2)
}

// tiedPairs sums, over runs of equal (a[i], b[i]) in sorted order, the pairs inside each run.
func tiedPairs[T Float](a, b []T) T {
	var run, total T
	for i := range a {
		if i > 0 && a[i] == a[i-1] && (b == nil || b[i] == b[i-1]) {
			total += run
			run++
		} else {
			run = 1
		}
	}
	return total
}

func pairLess[T Float](x, y []T, i, j int) bool {
	return x[i] < x[j] || (x[i] == x[j] && y[i] < y[j])
}

func pairSift[T Float](x, y []T, root, end int) {
	for root < end/2 {
		child := 2*root + 1
		if child+1 < end && pairLess(x, y, child, child+1) {
			child++
		}
		if !pairLess(x, y, root, child) {
			return
		}
		x[root], x[child] = x[child], x[root]
		y[root], y[child] = y[child], y[root]
		root = child
	}
}

func pairSort[T Float](x, y []T) {
	for root := len(x)/2 - 1; root >= 0; root-- {
		pairSift(x, y, root, len(x))
	}
	for end := len(x) - 1; end >= 1; end-- {
		x[0], x[end] = x[end], x[0]
		y[0], y[end] = y[end], y[0]
		pairSift(x, y, 0, end)
	}
}

func mergeInversions[T Float](values, buffer []T) T {
	var inversions T
	n := len(values)
	for width := 1; width < n; width *= 2 {
		for start := 0; start < n; start += 2 * width {
			end := min(start+2*width, n)
			mid := min(start+width, end)
			i, j := start, mid
			for k := start; k < end; k++ {
				if j < end && (i >= mid || values[j] < values[i]) {
					c, ok := countOf[T](uint64(mid - i))
					if !ok {
						c = T(math.NaN())
					}
					inversions += c
					buffer[k] = values[j]
					j++
				} else {
					buffer[k] = values[i]
					i++
				}
			}
		}
		copy(values, buffer[:n])
	}
	return inversions
}
