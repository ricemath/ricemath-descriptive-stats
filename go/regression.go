package stats

import (
	"math"
	"slices"
)

// LineFit is the result of a straight-line fit. Slope is y per x; Intercept, the
// standard errors, ResidualSD and Covariance use y units (or products of units);
// RSquared, TSlope and PSlope have no unit; DF is the residual degrees of freedom.
type LineFit[T Float] struct {
	Slope, Intercept, SlopeSE, InterceptSE, Covariance, RSquared, ResidualSD, TSlope, PSlope, DF T
}

// OriginFit is the result of a fit through the origin (y = slope x).
type OriginFit[T Float] struct {
	Slope, SlopeSE, RSquared, ResidualSD, TSlope, PSlope, DF T
}

// Band holds the fitted value and its confidence and prediction limits, in y units.
type Band[T Float] struct {
	Estimate, ConfLower, ConfUpper, PredLower, PredUpper T
}

// FitSummary is the summary of a polynomial or multiple fit.
type FitSummary[T Float] struct {
	RSquared, ResidualSD, DF T
}

// TheilSenFit is the result of a Theil-Sen fit: the median slope (y per x), the
// intercept (y units) and the confidence range of the slope.
type TheilSenFit[T Float] struct {
	Slope, Intercept, SlopeLower, SlopeUpper T
}

func regInf[T Float](sign int) T { return T(math.Inf(sign)) }

func regCount[T Float](n int) (T, error) {
	c, ok := countOf[T](n)
	if !ok {
		return 0, invalid("data", "has too many values for this type")
	}
	return c, nil
}

func cfCoefficient[T Float](a, b, x T, k int) T {
	m, ok := countOf[T](k / 2)
	if !ok {
		return T(math.NaN())
	}
	if k%2 == 0 {
		return m * (b - m) * x / ((a + m + m - 1) * (a + m + m))
	}
	return -((a + m) * (a + b + m) * x) / ((a + m + m) * (a + m + m + 1))
}

func cfEval[T Float](a, b, x T, terms int) T {
	g := T(1)
	for k := terms; k >= 1; k-- {
		g = 1 + cfCoefficient(a, b, x, k)/g
	}
	return 1 / g
}

func cfValue[T Float](a, b, x T) T {
	terms := 16
	prev := cfEval(a, b, x, terms)
	for terms < 16384 {
		terms *= 2
		cur := cfEval(a, b, x, terms)
		settled := abs(cur-prev) <= 4*epsilon[T]()*abs(cur)
		prev = cur
		if settled {
			break
		}
	}
	return prev
}

func incBeta[T Float](a, b, x, xc T) T {
	if x <= 0 {
		return 0
	}
	if xc <= 0 {
		return 1
	}
	front := exp((lnGamma(a+b) - lnGamma(a) - lnGamma(b)) + a*ln(x) + b*ln(xc))
	if x < (a+1)/(a+b+2) {
		return front / a * cfValue(a, b, x)
	}
	return 1 - front/b*cfValue(b, a, xc)
}

func studentTwoSidedP[T Float](t, df T) T {
	t2 := t * t
	if t2 == 0 {
		return 1
	}
	if !isFinite(t2) {
		return 0
	}
	s := df + t2
	return incBeta(df*0.5, 0.5, df/s, t2/s)
}

func solveDecreasing[T Float](f func(T) T, target T) T {
	lo, hi := T(0), T(1)
	for range 1100 {
		if f(hi) < target {
			break
		}
		lo = hi
		hi *= 2
	}
	for range 200 {
		mid := midpoint(lo, hi)
		if mid <= lo || mid >= hi {
			break
		}
		if f(mid) < target {
			hi = mid
		} else {
			lo = mid
		}
	}
	return midpoint(lo, hi)
}

func studentQuantile[T Float](df, level T) T {
	return solveDecreasing(func(t T) T { return studentTwoSidedP(t, df) }, 1-level)
}

func normalQuantile[T Float](level T) T {
	return solveDecreasing(func(z T) T { return normalSF(z) * 2 }, 1-level)
}

func regLevel[T Float](level T) error {
	if isFinite(level) && level > 0 && level < 1 {
		return nil
	}
	return invalid("level", "must be finite, above 0 and below 1")
}

func regPair[T Float](x, y []T, minLen int) (T, error) {
	n, err := checkData("x", x, minLen)
	if err != nil {
		return 0, err
	}
	if _, err = checkData("y", y, minLen); err != nil {
		return 0, err
	}
	if len(x) != len(y) {
		return 0, invalid("y", "must have the length of x")
	}
	return n, nil
}

func regWeights[T Float](x, weights []T) error {
	if _, err := checkData("weights", weights, len(x)); err != nil {
		return err
	}
	if len(weights) != len(x) {
		return invalid("weights", "must have the length of x")
	}
	for _, w := range weights {
		if w < 0 {
			return invalid("weights", "must not be negative")
		}
	}
	return nil
}

func slopeTest[T Float](slope, se, df T) (t, p T, err error) {
	switch {
	case se > 0:
		t, err = finiteValue(slope / se)
		return t, studentTwoSidedP(t, df), err
	case slope > 0:
		return regInf[T](1), 0, nil
	case slope < 0:
		return regInf[T](-1), 0, nil
	}
	return 0, 0, noValue("slope and its standard error are both zero")
}

type regMoments[T Float] struct{ w, nz, xbar, ybar, sxx, sxy, syy T }

func wt[T Float](w []T, i int) T {
	if w == nil {
		return 1
	}
	return w[i]
}

func weightedMeanOf[T Float](v, w []T, total T) T {
	var s sum[T]
	for i, a := range v {
		s.add(a * wt(w, i))
	}
	m := s.value() / total
	var c sum[T]
	for i, a := range v {
		c.add(wt(w, i) * (a - m))
	}
	return m + c.value()/total
}

func moments[T Float](x, y, w []T) (regMoments[T], error) {
	var tw sum[T]
	positive := 0
	for i := range x {
		v := wt(w, i)
		tw.add(v)
		if v > 0 {
			positive++
		}
	}
	total := tw.value()
	if !above(total, 0) || !isFinite(total) {
		return regMoments[T]{}, invalid("weights", "must have a positive finite sum")
	}
	xbar, ybar := weightedMeanOf(x, w, total), weightedMeanOf(y, w, total)
	var sxx, sxy, syy sum[T]
	for i, a := range x {
		c := wt(w, i)
		dx, dy := a-xbar, y[i]-ybar
		sxx.add(c * dx * dx)
		sxy.add(c * dx * dy)
		syy.add(c * dy * dy)
	}
	nz, err := regCount[T](positive)
	return regMoments[T]{total, nz, xbar, ybar, sxx.value(), sxy.value(), syy.value()}, err
}

type regLine[T Float] struct {
	fit                LineFit[T]
	xbar, ybar, sxx, w T
}

func lineCore[T Float](x, y, w []T) (regLine[T], error) {
	var zero regLine[T]
	m, err := moments(x, y, w)
	if err != nil {
		return zero, err
	}
	if m.nz < 3 {
		return zero, invalid("x", "needs at least 3 points with positive weight")
	}
	if !above(m.sxx, 0) {
		return zero, invalid("x", "all x are equal")
	}
	slope, err := finiteValue(m.sxy / m.sxx)
	if err != nil {
		return zero, err
	}
	var ssr sum[T]
	for i, a := range x {
		r := (y[i] - m.ybar) - slope*(a-m.xbar)
		ssr.add(wt(w, i) * r * r)
	}
	if !above(m.syy, 0) {
		return zero, noValue("y is constant: r_squared is not defined")
	}
	df := m.nz - 2
	sigma2 := ssr.value() / df
	slopeVar := sigma2 / m.sxx
	slopeSE := sqrt(slopeVar)
	t, p, err := slopeTest(slope, slopeSE, df)
	if err != nil {
		return zero, err
	}
	icpt, err := finiteValue(m.ybar - slope*m.xbar)
	if err != nil {
		return zero, err
	}
	iSE, err := finiteValue(sqrt(sigma2/m.w + slopeVar*m.xbar*m.xbar))
	if err != nil {
		return zero, err
	}
	cov, err := finiteValue(-m.xbar * slopeVar)
	if err != nil {
		return zero, err
	}
	fit := LineFit[T]{slope, icpt, slopeSE, iSE, cov, 1 - ssr.value()/m.syy, sqrt(sigma2), t, p, df}
	return regLine[T]{fit, m.xbar, m.ybar, m.sxx, m.w}, nil
}

// LinearFit fits y = intercept + slope x by least squares. x and y have equal
// length, at least 3 values. InvalidInputError names "x" or "y"; NoValueError
// means constant y or a result that is not finite.
func LinearFit[T Float](x, y []T) (LineFit[T], error) {
	if _, err := regPair(x, y, 3); err != nil {
		return LineFit[T]{}, err
	}
	l, err := lineCore(x, y, nil)
	return l.fit, err
}

// LinearFitWeighted is LinearFit with a non-negative weight for each point.
// InvalidInputError also names "weights".
func LinearFitWeighted[T Float](x, y, weights []T) (LineFit[T], error) {
	if _, err := regPair(x, y, 3); err != nil {
		return LineFit[T]{}, err
	}
	if err := regWeights(x, weights); err != nil {
		return LineFit[T]{}, err
	}
	l, err := lineCore(x, y, weights)
	return l.fit, err
}

// LinearFitOrigin fits y = slope x (at least 2 points). Slope is y per x.
func LinearFitOrigin[T Float](x, y []T) (OriginFit[T], error) {
	var zero OriginFit[T]
	n, err := regPair(x, y, 2)
	if err != nil {
		return zero, err
	}
	var sxxS, sxyS, syyS sum[T]
	for i, a := range x {
		sxxS.add(a * a)
		sxyS.add(a * y[i])
		syyS.add(y[i] * y[i])
	}
	sxx, sxy, syy := sxxS.value(), sxyS.value(), syyS.value()
	if !above(sxx, 0) {
		return zero, invalid("x", "all x are zero")
	}
	if !above(syy, 0) {
		return zero, noValue("every y is zero: r_squared is not defined")
	}
	slope, err := finiteValue(sxy / sxx)
	if err != nil {
		return zero, err
	}
	var ssrS sum[T]
	for i, a := range x {
		r := y[i] - slope*a
		ssrS.add(r * r)
	}
	ssr := ssrS.value()
	df := n - 1
	sigma2 := ssr / df
	se := sqrt(sigma2 / sxx)
	t, p, err := slopeTest(slope, se, df)
	if err != nil {
		return zero, err
	}
	return OriginFit[T]{slope, se, 1 - ssr/syy, sqrt(sigma2), t, p, df}, nil
}

// LinearBand returns the fitted y at at with the two-sided confidence band of the
// line and the prediction band for one new point, both at level (above 0, below 1).
// InvalidInputError names "x", "y", "at" or "level".
func LinearBand[T Float](x, y []T, at, level T) (Band[T], error) {
	var zero Band[T]
	if _, err := regPair(x, y, 3); err != nil {
		return zero, err
	}
	if !isFinite(at) {
		return zero, invalid("at", "must be finite")
	}
	if err := regLevel(level); err != nil {
		return zero, err
	}
	l, err := lineCore(x, y, nil)
	if err != nil {
		return zero, err
	}
	est, err := finiteValue(l.ybar + l.fit.Slope*(at-l.xbar))
	if err != nil {
		return zero, err
	}
	d := at - l.xbar
	h := 1/l.w + d*d/l.sxx
	q := studentQuantile(l.fit.DF, level) * l.fit.ResidualSD
	conf, pred := q*sqrt(h), q*sqrt(1+h)
	b := Band[T]{Estimate: est}
	for _, v := range []struct {
		dst *T
		val T
	}{{&b.ConfLower, est - conf}, {&b.ConfUpper, est + conf}, {&b.PredLower, est - pred}, {&b.PredUpper, est + pred}} {
		if *v.dst, err = finiteValue(v.val); err != nil {
			return zero, err
		}
	}
	return b, nil
}

// FitWorkLen returns the work length for PolyFit and MultiFit with n points and
// p coefficients: n p + n + 3 p. It saturates at the largest int.
func FitWorkLen(n, p int) int {
	const top = int(^uint(0) >> 1)
	if n < 0 || p < 0 || (p != 0 && n > (top-n-3*p)/p) {
		return top
	}
	return n*p + n + 3*p
}

type qrParts[T Float] struct{ a, b, z, rd, cn []T }

func splitWork[T Float](work []T, n, p int) (qrParts[T], error) {
	if err := checkLen("work", len(work), FitWorkLen(n, p)); err != nil {
		return qrParts[T]{}, err
	}
	a, rest := work[:n*p], work[n*p:]
	b, rest := rest[:n], rest[n:]
	z, rest := rest[:p], rest[p:]
	rd, rest := rest[:p], rest[p:]
	return qrParts[T]{a, b, z, rd, rest[:p]}, nil
}

func norm2[T Float](v []T) T {
	var m T
	for _, e := range v {
		m = fmax(m, abs(e))
	}
	if !above(m, 0) {
		return 0
	}
	var s sum[T]
	for _, e := range v {
		r := e / m
		s.add(r * r)
	}
	return m * sqrt(s.value())
}

func reflectCol[T Float](tail []T, k int, vk, vtv T, col []T) {
	var d sum[T]
	d.add(vk * col[k])
	for i, vi := range tail {
		d.add(vi * col[k+1+i])
	}
	f := 2 * d.value() / vtv
	col[k] -= f * vk
	for i, vi := range tail {
		col[k+1+i] -= f * vi
	}
}

func factor[T Float](q qrParts[T], n, p int) error {
	for j := range p {
		q.cn[j] = norm2(q.a[j*n : (j+1)*n])
	}
	nt, err := regCount[T](n + p)
	if err != nil {
		return err
	}
	tol := nt * epsilon[T]()
	for k := range p {
		colk := q.a[k*n+k : (k+1)*n]
		akk := colk[0]
		norm := norm2(colk)
		if !above(norm, tol*q.cn[k]) {
			return noValue("the design matrix is rank deficient")
		}
		s := T(1)
		if akk < 0 {
			s = -1
		}
		vk := akk + s*norm
		vtv := 2 * norm * (norm + abs(akk))
		q.rd[k] = -s * norm
		tail := colk[1:]
		for c := k + 1; c < p; c++ {
			reflectCol(tail, k, vk, vtv, q.a[c*n:(c+1)*n])
		}
		reflectCol(tail, k, vk, vtv, q.b)
	}
	return nil
}

func backSubstitute[T Float](q qrParts[T], n, p int, coef, se []T) {
	r := func(j, l int) T { return q.a[l*n+j] }
	for j := p - 1; j >= 0; j-- {
		var s sum[T]
		for l := j + 1; l < p; l++ {
			s.add(r(j, l) * coef[l])
		}
		coef[j] = (q.b[j] - s.value()) / q.rd[j]
	}
	clear(se[:p])
	for c := range p {
		q.z[c] = 1 / q.rd[c]
		for j := c - 1; j >= 0; j-- {
			var s sum[T]
			for l := j + 1; l <= c; l++ {
				s.add(r(j, l) * q.z[l])
			}
			q.z[j] = -s.value() / q.rd[j]
		}
		for j := 0; j <= c; j++ {
			se[j] += q.z[j] * q.z[j]
		}
	}
}

func qrSolve[T Float](q qrParts[T], n, p int, coef, se []T) (FitSummary[T], error) {
	var zero FitSummary[T]
	if err := checkLen("coef", len(coef), p); err != nil {
		return zero, err
	}
	if err := checkLen("se", len(se), p); err != nil {
		return zero, err
	}
	nf, err := regCount[T](n)
	if err != nil {
		return zero, err
	}
	var ys sum[T]
	for _, v := range q.b {
		ys.add(v)
	}
	ybar := ys.value() / nf
	var sstS sum[T]
	for _, v := range q.b {
		sstS.add((v - ybar) * (v - ybar))
	}
	sst := sstS.value()
	if err = factor(q, n, p); err != nil {
		return zero, err
	}
	backSubstitute(q, n, p, coef, se)
	var ssrS sum[T]
	for _, v := range q.b[p:] {
		ssrS.add(v * v)
	}
	ssr := ssrS.value()
	df, err := regCount[T](n - p)
	if err != nil {
		return zero, err
	}
	sd := sqrt(ssr / df)
	for i := range p {
		se[i] = sd * sqrt(se[i])
	}
	if !above(sst, 0) {
		return zero, noValue("y is constant: r_squared is not defined")
	}
	for _, v := range append(slices.Clone(coef[:p]), se[:p]...) {
		if _, err = finiteValue(v); err != nil {
			return zero, err
		}
	}
	return FitSummary[T]{1 - ssr/sst, sd, df}, nil
}

// PolyFit fits a polynomial of degree in x - center. work has FitWorkLen(len(x),
// degree+1) values; coef and se have degree+1 values and receive the
// coefficients in ascending powers of x - center and their standard errors.
// InvalidInputError names "x", "y", "center", "work", "coef" or "se"; NoValueError
// means a rank-deficient design or constant y.
func PolyFit[T Float](x, y []T, degree int, center T, work, coef, se []T) (FitSummary[T], error) {
	if degree < 0 || degree == int(^uint(0)>>1) {
		return FitSummary[T]{}, invalid("degree", "is too large")
	}
	p, n := degree+1, len(x)
	if _, err := regPair(x, y, p+1); err != nil {
		return FitSummary[T]{}, err
	}
	if !isFinite(center) {
		return FitSummary[T]{}, invalid("center", "must be finite")
	}
	q, err := splitWork(work, n, p)
	if err != nil {
		return FitSummary[T]{}, err
	}
	for j := range p {
		for i := range n {
			if j == 0 {
				q.a[j*n+i] = 1
			} else {
				q.a[j*n+i] = x[i] - center
			}
		}
	}
	for j := 2; j < p; j++ {
		for i := range n {
			q.a[j*n+i] *= q.a[(j-1)*n+i]
		}
	}
	copy(q.b, y)
	return qrSolve(q, n, p, coef, se)
}

// MultiFit fits y on the columns of design (row-major, len(y) rows). work has
// FitWorkLen(len(y), columns) values; coef and se have columns values.
// InvalidInputError names "y", "design", "work", "coef" or "se".
func MultiFit[T Float](design []T, columns int, y []T, work, coef, se []T) (FitSummary[T], error) {
	n, p := len(y), columns
	if _, err := checkData("y", y, p+1); err != nil {
		return FitSummary[T]{}, err
	}
	if p <= 0 || len(design) != n*p {
		return FitSummary[T]{}, invalid("design", "must hold n * columns values")
	}
	if _, err := checkData("design", design, 0); err != nil {
		return FitSummary[T]{}, err
	}
	q, err := splitWork(work, n, p)
	if err != nil {
		return FitSummary[T]{}, err
	}
	for j := range p {
		for i := range n {
			q.a[j*n+i] = design[i*p+j]
		}
	}
	copy(q.b, y)
	return qrSolve(q, n, p, coef, se)
}

// TheilSenWorkLen returns the work length for TheilSen: max(n (n - 1) / 2, n).
func TheilSenWorkLen(n int) int {
	const top = int(^uint(0) >> 1)
	if n > 1 && n > top/(n-1) {
		return top
	}
	return max(n*max(n-1, 0)/2, n)
}

func floorIndex[T Float](v T, last int) int {
	low, high := 0, last
	for low < high {
		mid := high - (high-low)/2
		if c, ok := countOf[T](mid); ok && c <= v {
			low = mid
		} else {
			high = mid - 1
		}
	}
	return low
}

// TheilSen fits the median of the pair slopes with a confidence range for the
// slope at level. work has TheilSenWorkLen(len(x)) values. InvalidInputError
// names "x", "y", "level" or "work"; NoValueError means a result that is not finite.
func TheilSen[T Float](x, y []T, level T, work []T) (TheilSenFit[T], error) {
	var zero TheilSenFit[T]
	nf, err := regPair(x, y, 2)
	if err != nil {
		return zero, err
	}
	if err = regLevel(level); err != nil {
		return zero, err
	}
	n := len(x)
	if err = checkLen("work", len(work), TheilSenWorkLen(n)); err != nil {
		return zero, err
	}
	pairs := 0
	for i := range n {
		for j := i + 1; j < n; j++ {
			if dx := x[j] - x[i]; dx != 0 {
				if work[pairs], err = finiteValue((y[j] - y[i]) / dx); err != nil {
					return zero, err
				}
				pairs++
			}
		}
	}
	if pairs == 0 {
		return zero, invalid("x", "all x are equal")
	}
	slopes := work[:pairs]
	slices.SortFunc(slopes, totalCmp[T])
	mid := pairs / 2
	slope := slopes[mid]
	if pairs%2 == 0 {
		slope = midpoint(slopes[mid-1], slopes[mid])
	}
	c := normalQuantile(level) * sqrt(nf*(nf-1)*(2*nf+5)/18)
	pf, err := regCount[T](pairs)
	if err != nil {
		return zero, err
	}
	lo := floorIndex((pf-c)*0.5, pairs-1)
	lower, upper := slopes[lo], slopes[pairs-1-lo]
	resid := work[:n]
	for i := range resid {
		resid[i] = y[i] - slope*x[i]
	}
	icpt, err := Median(resid)
	if err != nil {
		return zero, err
	}
	return TheilSenFit[T]{slope, icpt, lower, upper}, nil
}

// above reports a > b; it is false when either is NaN.
func above[T Float](a, b T) bool { return a > b }
