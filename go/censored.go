package stats

import (
	"cmp"
	"math"
	"slices"
)

// Censoring is the kind of the limits of a data set.
type Censoring int

const (
	// CensoringRight means each limit is a lower limit: the true value is larger.
	CensoringRight Censoring = iota
	// CensoringLeft means each limit is an upper limit: the true value is smaller.
	CensoringLeft
)

// KaplanMeierResult is the result of KaplanMeier.
type KaplanMeierResult[T Float] struct {
	// Steps is the number of distinct detected values; the output slices hold that many entries.
	Steps int
	// BelowFirst estimates P(X < y_1): 0 for right limits, the product over all steps for left limits.
	BelowFirst T
	// BelowFirstVariance is the Greenwood variance of BelowFirst.
	BelowFirstVariance T
}

// KaplanMeierMeanResult is the result of KaplanMeierMean.
type KaplanMeierMeanResult[T Float] struct {
	// Mean of the estimated distribution.
	Mean T
	// Variance of the mean.
	Variance T
	// Restricted is true when the estimate does not reach its end at the last step; the mean is then a bound.
	Restricted bool
}

// CensoredInterval is an interval for a probability.
type CensoredInterval[T Float] struct{ Low, High T }

type kmStep[T Float] struct {
	y              T
	n1, n2, d1, d2 int
}

// kmPool is one or two samples with flags, addressed by one pooled index.
type kmPool[T Float] struct {
	x, y   []T
	xd, yd []bool
}

func cnt[T Float](n int) T {
	v, ok := countOf[T](n)
	if !ok {
		return T(math.NaN())
	}
	return v
}

func (p kmPool[T]) size() int { return len(p.x) + len(p.y) }

func (p kmPool[T]) val(i int) T {
	if i < len(p.x) {
		return p.x[i]
	}
	return p.y[i-len(p.x)]
}

func (p kmPool[T]) det(i int) bool {
	if i < len(p.x) {
		return p.xd[i]
	}
	return p.yd[i-len(p.x)]
}

func (p kmPool[T]) sorted(order []int) ([]int, error) {
	if err := checkLen("order", len(order), p.size()); err != nil {
		return nil, err
	}
	ord := order[:p.size()]
	for i := range ord {
		ord[i] = i
	}
	slices.SortFunc(ord, func(i, j int) int {
		a, b := p.val(i), p.val(j)
		switch {
		case a < b:
			return -1
		case a > b:
			return 1
		}
		return cmp.Compare(i, j)
	})
	return ord, nil
}

// walk calls f at each distinct detected value in increasing order of the
// reflected values (left: from the largest value down, y with the sign changed).
func (p kmPool[T]) walk(ord []int, left bool, f func(kmStep[T])) {
	n := len(ord)
	at := func(q int) int {
		if left {
			return ord[n-1-q]
		}
		return ord[q]
	}
	passed1, passed2 := 0, 0
	for q0 := 0; q0 < n; {
		v := p.val(at(q0))
		c1, c2, d1, d2 := 0, 0, 0, 0
		q := q0
		for q < n && p.val(at(q)) == v {
			i := at(q)
			det := 0
			if p.det(i) {
				det = 1
			}
			if i < len(p.x) {
				c1++
				d1 += det
			} else {
				c2++
				d2 += det
			}
			q++
		}
		if d1+d2 > 0 {
			y := v
			if left {
				y = -v
			}
			f(kmStep[T]{y: y, n1: len(p.x) - passed1, n2: len(p.y) - passed2, d1: d1, d2: d2})
		}
		passed1 += c1
		passed2 += c2
		q0 = q
	}
}

func kmSingle[T Float](values []T, detected []bool) (kmPool[T], error) {
	if _, err := checkData("values", values, 1); err != nil {
		return kmPool[T]{}, err
	}
	if len(values) != len(detected) {
		return kmPool[T]{}, invalid("detected", "must have the length of the values")
	}
	return kmPool[T]{x: values, xd: detected}, nil
}

// greenwood is the term d / (n (n - d)), 0 when n = d.
func greenwood[T Float](n, d int) T {
	if n == d {
		return 0
	}
	return cnt[T](d) / T(cnt[T](n)*cnt[T](n-d))
}

// KaplanMeier returns the product-limit estimate of F(t) = P(X <= t) for data
// with limits, with the Greenwood variance. For each distinct detected value
// y_1 < ... < y_r the outputs hold y_j, F(y_j) and its variance. detected is
// true for a measured value, false for a limit. order needs len(values)
// entries; the outputs need r entries each. InvalidInputError names values,
// detected, order, out_values, out_cdf or out_variance. NoValueError means no
// value is detected.
func KaplanMeier[T Float](values []T, detected []bool, censoring Censoring, order []int, outValues, outCDF, outVariance []T) (KaplanMeierResult[T], error) {
	pool, err := kmSingle(values, detected)
	if err != nil {
		return KaplanMeierResult[T]{}, err
	}
	ord, err := pool.sorted(order)
	if err != nil {
		return KaplanMeierResult[T]{}, err
	}
	left := censoring == CensoringLeft
	r := 0
	pool.walk(ord, left, func(kmStep[T]) { r++ })
	if r == 0 {
		return KaplanMeierResult[T]{}, noValue("no value is detected")
	}
	if err := checkLen("out_values", len(outValues), r); err != nil {
		return KaplanMeierResult[T]{}, err
	}
	if err := checkLen("out_cdf", len(outCDF), r); err != nil {
		return KaplanMeierResult[T]{}, err
	}
	if err := checkLen("out_variance", len(outVariance), r); err != nil {
		return KaplanMeierResult[T]{}, err
	}
	s, g, k := T(1), T(0), 0
	pool.walk(ord, left, func(st kmStep[T]) {
		n, d := st.n1, st.d1
		if left {
			j := r - 1 - k
			outValues[j] = -st.y
			outCDF[j] = s
			outVariance[j] = T(T(s*s) * g)
		}
		s = T(s * (1 - T(cnt[T](d)/cnt[T](n))))
		g += greenwood[T](n, d)
		if !left {
			outValues[k] = st.y
			outCDF[k] = 1 - s
			outVariance[k] = T(T(s*s) * g)
		}
		k++
	})
	res := KaplanMeierResult[T]{Steps: r}
	if left {
		res.BelowFirst, res.BelowFirstVariance = s, T(T(s*s)*g)
	}
	return res, nil
}

func kmCheckSteps[T Float](values, cdf []T, below T) error {
	if _, err := checkData("steps_values", values, 1); err != nil {
		return err
	}
	if len(values) != len(cdf) {
		return invalid("steps_cdf", "must have the length of the values")
	}
	if _, err := checkData("steps_cdf", cdf, 1); err != nil {
		return err
	}
	if !isFinite(below) {
		return invalid("below_first", "must be finite")
	}
	return nil
}

// KaplanMeierAt returns the estimate F(t) from the outputs of KaplanMeier:
// belowFirst for t < y_1, else F(y_j) of the largest y_j <= t. t has the unit
// of the data; stepsValues must be increasing. InvalidInputError names t,
// steps_values, steps_cdf or below_first.
func KaplanMeierAt[T Float](t T, stepsValues, stepsCDF []T, belowFirst T) (T, error) {
	if !isFinite(t) {
		return 0, invalid("t", "must be finite")
	}
	if err := kmCheckSteps(stepsValues, stepsCDF, belowFirst); err != nil {
		return 0, err
	}
	k := 0
	for k < len(stepsValues) && stepsValues[k] <= t {
		k++
	}
	if k == 0 {
		return belowFirst, nil
	}
	return stepsCDF[k-1], nil
}

// KaplanMeierQuantile returns the smallest y_j with F(y_j) >= p, for p above 0
// and below 1; p = 1/2 is the median. InvalidInputError names p or an input of
// KaplanMeierAt. NoValueError means p <= belowFirst (the quantile lies among
// the upper limits) or no F(y_j) reaches p (it lies among the lower limits).
func KaplanMeierQuantile[T Float](p T, stepsValues, stepsCDF []T, belowFirst T) (T, error) {
	if !(p > 0 && p < 1) { //nolint:staticcheck // the negation also rejects NaN
		return 0, invalid("p", "must be above 0 and below 1")
	}
	if err := kmCheckSteps(stepsValues, stepsCDF, belowFirst); err != nil {
		return 0, err
	}
	if p <= belowFirst {
		return 0, noValue("the quantile lies among the upper limits")
	}
	for j, f := range stepsCDF {
		if f >= p {
			return stepsValues[j], nil
		}
	}
	return 0, noValue("the quantile lies among the lower limits")
}

// kmTerms calls f(S_j, y_(j+1) - y_j, h_j) for each reflected step; it returns
// the first reflected value, the last S_j and whether a step exists.
func kmTerms[T Float](pool kmPool[T], ord []int, left bool, top T, f func(s, delta, h T)) (first, last T, ok bool) {
	s := T(1)
	var py, ps, ph T
	pending := false
	pool.walk(ord, left, func(st kmStep[T]) {
		s = T(s * (1 - T(cnt[T](st.d1)/cnt[T](st.n1))))
		if !ok {
			first, ok = st.y, true
		}
		if pending {
			f(ps, st.y-py, ph)
		}
		py, ps, ph, pending = st.y, s, greenwood[T](st.n1, st.d1), true
	})
	if pending {
		f(ps, top-py, ph)
	}
	return first, s, ok
}

// KaplanMeierMean returns the mean of the product-limit estimate with its
// variance. Restricted is true when the estimate does not reach its end, so the
// mean is a bound. InvalidInputError names values, detected or order.
// NoValueError means no value is detected or the result is not finite.
func KaplanMeierMean[T Float](values []T, detected []bool, censoring Censoring, order []int) (KaplanMeierMeanResult[T], error) {
	pool, err := kmSingle(values, detected)
	if err != nil {
		return KaplanMeierMeanResult[T]{}, err
	}
	ord, err := pool.sorted(order)
	if err != nil {
		return KaplanMeierMeanResult[T]{}, err
	}
	left := censoring == CensoringLeft
	top := T(math.Inf(-1))
	for _, v := range values {
		if left {
			v = -v
		}
		top = fmax(top, v)
	}
	var total sum[T]
	first, lastS, ok := kmTerms(pool, ord, left, top, func(s, delta, _ T) { total.add(T(s * delta)) })
	if !ok {
		return KaplanMeierMeanResult[T]{}, noValue("no value is detected")
	}
	t := total.value()
	part := T(0)
	var vr sum[T]
	kmTerms(pool, ord, left, top, func(s, delta, h T) {
		a := t - part
		vr.add(T(T(a*a) * h))
		part += T(s * delta)
	})
	mean := first + t
	if _, err := finiteValue(mean); err != nil {
		return KaplanMeierMeanResult[T]{}, err
	}
	variance, err := finiteValue(vr.value())
	if err != nil {
		return KaplanMeierMeanResult[T]{}, err
	}
	if left {
		mean = -mean
	}
	return KaplanMeierMeanResult[T]{Mean: mean, Variance: variance, Restricted: lastS > 0}, nil
}

// normalUpperPoint returns z with P(Z > z) = q for the standard normal law, by bisection.
func normalUpperPoint(q float64) float64 {
	lo, hi := 0.0, 40.0
	for range 200 {
		mid := midpoint(lo, hi)
		if normalSF(mid) > q {
			lo = mid
		} else {
			hi = mid
		}
	}
	return midpoint(lo, hi)
}

// KaplanMeierInterval returns an interval [Low, High] for F at one point that
// stays between 0 and 1: the normal interval of ln(-ln P), with P = cdf for
// left limits and P = 1 - cdf for right limits. level is above 0 and below 1.
// InvalidInputError names cdf, variance or level. NoValueError means P = 0 or P = 1.
func KaplanMeierInterval[T Float](cdf, variance T, censoring Censoring, level T) (CensoredInterval[T], error) {
	if !(isFinite(cdf) && cdf >= 0 && cdf <= 1) { //nolint:staticcheck // the negation also rejects NaN
		return CensoredInterval[T]{}, invalid("cdf", "must be finite, at least 0 and at most 1")
	}
	if !(isFinite(variance) && variance >= 0) { //nolint:staticcheck // the negation also rejects NaN
		return CensoredInterval[T]{}, invalid("variance", "must be finite and not negative")
	}
	if !(level > 0 && level < 1) { //nolint:staticcheck // the negation also rejects NaN
		return CensoredInterval[T]{}, invalid("level", "must be above 0 and below 1")
	}
	right := censoring == CensoringRight
	p := cdf
	if right {
		p = 1 - cdf
	}
	if !(p > 0 && p < 1) { //nolint:staticcheck // the negation also rejects NaN
		return CensoredInterval[T]{}, noValue("the estimate is 0 or 1")
	}
	z := fromF64[T](normalUpperPoint(toF64(T(T(1-level) * fromF64[T](1.0/2.0)))))
	lnP := ln(p)
	u := T(T(z*sqrt(variance)) / T(p*abs(lnP)))
	shrunk := exp(T(exp(u) * lnP))
	grown := exp(T(exp(-u) * lnP))
	if right {
		return CensoredInterval[T]{Low: 1 - grown, High: 1 - shrunk}, nil
	}
	return CensoredInterval[T]{Low: shrunk, High: grown}, nil
}

// CensoredWeight is the weight of the terms of LogrankTest.
type CensoredWeight int

const (
	// CensoredWeightLogrank gives each distinct detected value the weight 1.
	CensoredWeightLogrank CensoredWeight = iota
	// CensoredWeightGehan gives each distinct detected value the weight n_j (the size of the risk set).
	CensoredWeightGehan
)

// LogrankResult is the result of LogrankTest.
type LogrankResult[T Float] struct {
	// Score is the weighted score L.
	Score T
	// Variance is the variance V of the score.
	Variance T
	// Statistic is the standardized statistic; positive means larger values in the first sample.
	Statistic T
	// PValue is the normal tail of the alternative.
	PValue T
}

// CensoredKendall is the result of GeneralizedKendall.
type CensoredKendall[T Float] struct {
	// Tau is S / sqrt(A2 B2).
	Tau T
	// Score is S.
	Score T
	// Variance is the variance of S over all pairings of x with y.
	Variance T
	// Statistic is S / sqrt(Variance).
	Statistic T
	// PValue is the normal tail of the alternative, without continuity correction.
	PValue T
}

func kmFlags(values, detected int, name string) error {
	if values != detected {
		return invalid(name, "must have the length of the values")
	}
	return nil
}

func censoredTail[T Float](z T, alternative Alternative) T {
	switch alternative { //nolint:exhaustive // the two-sided case is the fall-through below
	case AlternativeGreater:
		return normalSF(z)
	case AlternativeLess:
		return normalSF(-z)
	}
	return fmin(T(2*normalSF(abs(z))), 1)
}

// LogrankTest compares two samples with the same kind of limits by a log-rank
// or Gehan test. At each distinct detected value j of the pooled data n1j, n2j
// are the risk sets and d1j, d2j the detected counts; nj = n1j + n2j, dj =
// d1j + d2j. With the weight wj (1 for CensoredWeightLogrank, nj for
// CensoredWeightGehan): L = sum wj (d1j - dj n1j/nj) and V = sum wj^2 dj
// (n1j/nj)(n2j/nj)(nj - dj)/(nj - 1). The statistic is -L/sqrt(V) for right
// limits and L/sqrt(V) for left limits, so a positive value means larger
// values in the first sample. order needs len(x)+len(y) entries.
// InvalidInputError names x, y, x_detected, y_detected or order.
// NoValueError means no value is detected or V = 0.
func LogrankTest[T Float](x []T, xDetected []bool, y []T, yDetected []bool, censoring Censoring, weight CensoredWeight, alternative Alternative, order []int) (LogrankResult[T], error) {
	var zero LogrankResult[T]
	if _, err := checkData("x", x, 1); err != nil {
		return zero, err
	}
	if err := kmFlags(len(x), len(xDetected), "x_detected"); err != nil {
		return zero, err
	}
	if _, err := checkData("y", y, 1); err != nil {
		return zero, err
	}
	if err := kmFlags(len(y), len(yDetected), "y_detected"); err != nil {
		return zero, err
	}
	pool := kmPool[T]{x: x, xd: xDetected, y: y, yd: yDetected}
	ord, err := pool.sorted(order)
	if err != nil {
		return zero, err
	}
	var score, variance sum[T]
	seen := false
	pool.walk(ord, censoring == CensoringLeft, func(st kmStep[T]) {
		seen = true
		n1, n2 := cnt[T](st.n1), cnt[T](st.n2)
		d1, d := cnt[T](st.d1), cnt[T](st.d1+st.d2)
		n := n1 + n2
		w := T(1)
		if weight == CensoredWeightGehan {
			w = n
		}
		score.add(T(w * (d1 - T(d*n1/n))))
		if n > 1 {
			variance.add(T(T(T(T(T(T(w*w)*d)*T(n1/n))*T(n2/n))*(n-d)) / (n - 1)))
		}
	})
	l, v := score.value(), variance.value()
	if !seen || isNaN(v) || v <= 0 {
		return zero, noValue("no value is detected or the variance is zero")
	}
	root := sqrt(v)
	statistic := l / root
	if censoring == CensoringRight {
		statistic = -l / root
	}
	return LogrankResult[T]{Score: l, Variance: v, Statistic: statistic, PValue: censoredTail(statistic, alternative)}, nil
}

// certain is +1 when x_i is certainly smaller than x_j, -1 when certainly larger, else 0.
func certain[T Float](v []T, d []bool, left bool, i, j int) T {
	smaller := func(a, b int) bool {
		k := a
		if left {
			k = b
		}
		return v[a] < v[b] && d[k]
	}
	s1, s2 := smaller(i, j), smaller(j, i)
	switch {
	case s1 && !s2:
		return 1
	case !s1 && s2:
		return -1
	}
	return 0
}

// GeneralizedKendall measures the association of N >= 3 pairs in which x, y or
// both can be limits. a_ij is +1 when x_i is certainly smaller than x_j, -1
// when certainly larger and 0 when equal or not known; b_ij is the same for y.
// For right limits x_i is certainly smaller than x_j when x_i is detected and
// its value is below x_j; for left limits when x_j is detected and x_i is
// below x_j. S = sum a_ij b_ij over the ordered pairs. With A2 = sum a_ij^2,
// A3 = sum_i (sum_j a_ij)^2 - A2 and B2, B3 for b: Var(S) = 4 A3 B3 /
// (N (N-1)(N-2)) + 2 A2 B2 / (N (N-1)). Tau = S / sqrt(A2 B2) and
// Statistic = S / sqrt(Var(S)). InvalidInputError names x, y, x_detected or
// y_detected. NoValueError means A2 = 0, B2 = 0 or Var(S) = 0.
func GeneralizedKendall[T Float](x []T, xDetected []bool, xCensoring Censoring, y []T, yDetected []bool, yCensoring Censoring, alternative Alternative) (CensoredKendall[T], error) {
	var zero CensoredKendall[T]
	n, err := checkData("x", x, 3)
	if err != nil {
		return zero, err
	}
	if err := kmFlags(len(x), len(xDetected), "x_detected"); err != nil {
		return zero, err
	}
	if _, err := checkData("y", y, 3); err != nil {
		return zero, err
	}
	if err := kmFlags(len(x), len(y), "y"); err != nil {
		return zero, err
	}
	if err := kmFlags(len(y), len(yDetected), "y_detected"); err != nil {
		return zero, err
	}
	xl, yl := xCensoring == CensoringLeft, yCensoring == CensoringLeft
	var s, a2s, b2s, a3s, b3s sum[T]
	for i := range x {
		var ra, rb T
		for j := range x {
			a := certain(x, xDetected, xl, i, j)
			b := certain(y, yDetected, yl, i, j)
			s.add(T(a * b))
			a2s.add(T(a * a))
			b2s.add(T(b * b))
			ra += a
			rb += b
		}
		a3s.add(T(ra * ra))
		b3s.add(T(rb * rb))
	}
	a2, b2 := a2s.value(), b2s.value()
	a3, b3 := a3s.value()-a2, b3s.value()-b2
	if !(a2 > 0 && b2 > 0) { //nolint:staticcheck // the negation also rejects NaN
		return zero, noValue("no pair of x or of y has a known order")
	}
	score := s.value()
	n1 := n - 1
	variance := T(T(T(4*a3)*b3)/T(T(n*n1)*(n-2))) + T(T(T(2*a2)*b2)/T(n*n1))
	if isNaN(variance) || variance <= 0 {
		return zero, noValue("the variance of the score is zero")
	}
	statistic := score / sqrt(variance)
	return CensoredKendall[T]{Tau: score / sqrt(T(a2*b2)), Score: score, Variance: variance, Statistic: statistic, PValue: censoredTail(statistic, alternative)}, nil
}
