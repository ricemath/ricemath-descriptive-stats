package stats

// Running statistics for values that arrive one at a time, in fixed memory.
// Each type has Push for one value (or pair) and Merge to join two parts that
// were collected apart. Units: a mean, minimum, maximum and standard deviation
// are in the unit of the data; a variance in the unit squared; a skewness, a
// kurtosis and a correlation have no unit. Every pushed value must be finite.

func tooFew() error { return invalid("data", "has too few values") }

func finiteArg[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return invalid(name, "every value must be finite (no NaN, no infinity)")
}

func countFloat[T Float](n uint64) (T, error) {
	if n < 1<<53 {
		if c, ok := countOf[T](int(n)); ok {
			return c, nil
		}
	}
	return 0, invalid("data", "has too many values for this type")
}

func need(n, least uint64) error {
	if n < least {
		return tooFew()
	}
	return nil
}

func twoSum[T Float](a, b T) (hi, lo T) {
	s := T(a + b)
	bb := T(s - a)
	return s, T(T(a-T(s-bb)) + T(b-bb))
}

func addToMean[T Float](mean, lo, step T) (newMean, newLo T) {
	s, e := twoSum(mean, step)
	return twoSum(s, T(lo+e))
}

// RunningMoments keeps count, mean, minimum, maximum and the central sums M2, M3, M4.
type RunningMoments[T Float] struct {
	n              uint64
	mean, lo       T
	m2, m3, m4     T
	minimum, maxim T
}

// NewRunningMoments makes an empty state.
func NewRunningMoments[T Float]() *RunningMoments[T] { return &RunningMoments[T]{} }

// Push adds one value. It returns InvalidInput for NaN or infinity; the state stays unchanged.
func (r *RunningMoments[T]) Push(x T) error {
	if err := finiteArg("x", x); err != nil {
		return err
	}
	n := r.n + 1
	nf, err := countFloat[T](n)
	if err != nil {
		return err
	}
	if r.n == 0 {
		*r = RunningMoments[T]{n: 1, mean: x, minimum: x, maxim: x}
		return nil
	}
	three := T(3)
	d := T(T(x-r.mean) - r.lo)
	s := T(d / nf)
	s2 := T(s * s)
	term := T(T(d*s) * T(nf-1))
	m3Old, m2Old := r.m3, r.m2
	r.m4 = T(T(T(r.m4-T(T(4)*s*m3Old))+T(T(6)*s2*m2Old)) + T(term*s2*T(T(nf*nf)-T(three*nf)+three)))
	r.m3 = T(T(r.m3-T(three*s*m2Old)) + T(term*s*T(nf-2)))
	r.m2 = T(m2Old + term)
	r.mean, r.lo = addToMean(r.mean, r.lo, s)
	r.minimum = fmin(r.minimum, x)
	r.maxim = fmax(r.maxim, x)
	r.n = n
	return nil
}

// PushSlice adds every value of xs in order. All values are checked first; on an error the state is unchanged.
func (r *RunningMoments[T]) PushSlice(xs []T) error {
	for _, x := range xs {
		if err := finiteArg("x", x); err != nil {
			return err
		}
	}
	if _, err := countFloat[T](r.n + uint64(len(xs))); err != nil {
		return err
	}
	for _, x := range xs {
		if err := r.Push(x); err != nil {
			return err
		}
	}
	return nil
}

// Merge joins other into r, as if its values had been pushed here.
func (r *RunningMoments[T]) Merge(other *RunningMoments[T]) error {
	if other.n == 0 {
		return nil
	}
	if r.n == 0 {
		*r = *other
		return nil
	}
	total := r.n + other.n
	n, err := countFloat[T](total)
	if err != nil {
		return err
	}
	na, err := countFloat[T](r.n)
	if err != nil {
		return err
	}
	nb, err := countFloat[T](other.n)
	if err != nil {
		return err
	}
	delta := T(T(other.mean-r.mean) + T(other.lo-r.lo))
	p, q := T(delta*T(nb/n)), T(delta*T(na/n))
	p2, q2 := T(p*p), T(q*q)
	a2, a3, b2, b3 := r.m2, r.m3, other.m2, other.m3
	r.m4 = T(T(r.m4+other.m4) + T(T(4)*T(T(q*b3)-T(p*a3))) + T(T(6)*T(T(p2*a2)+T(q2*b2))) + T(T(na*p2)*p2+T(nb*q2)*q2))
	r.m3 = T(T(a3+b3) + T(T(3)*T(T(q*b2)-T(p*a2))) + T(T(T(nb*q2)*q)-T(T(na*p2)*p)))
	r.m2 = T(T(a2+b2) + T(na*p2) + T(nb*q2))
	r.mean, r.lo = addToMean(r.mean, r.lo, p)
	r.minimum = fmin(r.minimum, other.minimum)
	r.maxim = fmax(r.maxim, other.maxim)
	r.n = total
	return nil
}

// Count returns the number of values pushed.
func (r *RunningMoments[T]) Count() uint64 { return r.n }

// Mean returns the mean; InvalidInput for an empty state.
func (r *RunningMoments[T]) Mean() (T, error) {
	if err := need(r.n, 1); err != nil {
		return 0, err
	}
	return finiteValue(r.mean)
}

// Variance returns the sample variance (divisor n-1); InvalidInput for fewer than two values.
func (r *RunningMoments[T]) Variance() (T, error) {
	if err := need(r.n, 2); err != nil {
		return 0, err
	}
	nf, err := countFloat[T](r.n)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(r.m2 / T(nf-1)))
}

// VariancePopulation returns the population variance (divisor n); InvalidInput for an empty state.
func (r *RunningMoments[T]) VariancePopulation() (T, error) {
	if err := need(r.n, 1); err != nil {
		return 0, err
	}
	nf, err := countFloat[T](r.n)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(r.m2 / nf))
}

// StandardDeviation returns the square root of Variance.
func (r *RunningMoments[T]) StandardDeviation() (T, error) {
	v, err := r.Variance()
	if err != nil {
		return 0, err
	}
	return sqrt(v), nil
}

// StandardError returns the Type A standard uncertainty of the mean, sqrt(variance / n).
func (r *RunningMoments[T]) StandardError() (T, error) {
	v, err := r.Variance()
	if err != nil {
		return 0, err
	}
	nf, err := countFloat[T](r.n)
	if err != nil {
		return 0, err
	}
	return finiteValue(sqrt(T(v / nf)))
}

// Skewness returns g1 = m3 / m2^(3/2); BiasCorrected applies the factor of the batch Skewness.
func (r *RunningMoments[T]) Skewness(bias Bias) (T, error) {
	least := uint64(1)
	if bias == BiasCorrected {
		least = 3
	}
	if err := need(r.n, least); err != nil {
		return 0, err
	}
	if r.m2 <= 0 {
		return 0, noValue("zero variance")
	}
	n, err := countFloat[T](r.n)
	if err != nil {
		return 0, err
	}
	m2, m3 := T(r.m2/n), T(r.m3/n)
	g1 := T(m3 / T(m2*sqrt(m2)))
	if bias == BiasCorrected {
		g1 = T(T(g1*sqrt(T(n*T(n-1)))) / T(n-2))
	}
	return finiteValue(g1)
}

// Kurtosis returns the excess kurtosis g2 = m4 / m2^2 - 3; BiasCorrected applies the factor of the batch Kurtosis.
func (r *RunningMoments[T]) Kurtosis(bias Bias) (T, error) {
	least := uint64(1)
	if bias == BiasCorrected {
		least = 4
	}
	if err := need(r.n, least); err != nil {
		return 0, err
	}
	if r.m2 <= 0 {
		return 0, noValue("zero variance")
	}
	n, err := countFloat[T](r.n)
	if err != nil {
		return 0, err
	}
	m2, m4 := T(r.m2/n), T(r.m4/n)
	g2 := T(T(T(m4/m2)/m2) - 3)
	if bias == BiasCorrected {
		g2 = T(T(T(T(n+1)*g2)+6) * T(n-1) / T(T(n-2)*T(n-3)))
	}
	return finiteValue(g2)
}

// Min returns the smallest value pushed; InvalidInput for an empty state.
func (r *RunningMoments[T]) Min() (T, error) {
	if err := need(r.n, 1); err != nil {
		return 0, err
	}
	return r.minimum, nil
}

// Max returns the largest value pushed; InvalidInput for an empty state.
func (r *RunningMoments[T]) Max() (T, error) {
	if err := need(r.n, 1); err != nil {
		return 0, err
	}
	return r.maxim, nil
}

// Reset makes the state empty.
func (r *RunningMoments[T]) Reset() { *r = RunningMoments[T]{} }

// RunningWeighted keeps a weighted mean and weighted variance for weights above zero.
type RunningWeighted[T Float] struct {
	n        uint64
	sw, sw2  T
	mean, m2 T
}

// NewRunningWeighted makes an empty state.
func NewRunningWeighted[T Float]() *RunningWeighted[T] { return &RunningWeighted[T]{} }

// Push adds the value x with weight w. InvalidInput (x or w) for a bad input; NoValue when the sum of weights is not finite.
func (r *RunningWeighted[T]) Push(x, w T) error {
	if err := finiteArg("x", x); err != nil {
		return err
	}
	if !isFinite(w) || w <= 0 {
		return invalid("w", "must be finite and above 0")
	}
	n := r.n + 1
	if _, err := countFloat[T](n); err != nil {
		return err
	}
	sw := T(r.sw + w)
	sw2 := T(r.sw2 + T(w*w))
	if !isFinite(sw) || !isFinite(sw2) {
		return noValue("the sum of weights is not a finite value")
	}
	d := T(x - r.mean)
	mean := T(r.mean + T(d*T(w/sw)))
	r.m2 = T(r.m2 + T(T(w*d)*T(x-mean)))
	r.mean, r.sw, r.sw2, r.n = mean, sw, sw2, n
	return nil
}

// PushSlice adds pairs in order. Unequal lengths leave the state unchanged.
// A failing pair stops the call; earlier valid pairs remain in the state.
func (r *RunningWeighted[T]) PushSlice(xs, ws []T) error {
	if len(xs) != len(ws) {
		return invalid("w", "must have the length of x")
	}
	for i, x := range xs {
		if err := r.Push(x, ws[i]); err != nil {
			return err
		}
	}
	return nil
}

// Merge joins other into r.
func (r *RunningWeighted[T]) Merge(other *RunningWeighted[T]) error {
	if other.n == 0 {
		return nil
	}
	if r.n == 0 {
		*r = *other
		return nil
	}
	total := r.n + other.n
	if _, err := countFloat[T](total); err != nil {
		return err
	}
	sw := T(r.sw + other.sw)
	if !isFinite(sw) {
		return noValue("the sum of weights is not a finite value")
	}
	delta := T(other.mean - r.mean)
	r.m2 = T(T(r.m2+other.m2) + T(T(delta*delta)*T(r.sw*T(other.sw/sw))))
	r.mean = T(r.mean + T(delta*T(other.sw/sw)))
	r.sw2 = T(r.sw2 + other.sw2)
	r.sw = sw
	r.n = total
	return nil
}

// Count returns the number of values pushed.
func (r *RunningWeighted[T]) Count() uint64 { return r.n }

// SumOfWeights returns the sum of the weights.
func (r *RunningWeighted[T]) SumOfWeights() T { return r.sw }

// Mean returns the weighted mean; InvalidInput for an empty state.
func (r *RunningWeighted[T]) Mean() (T, error) {
	if err := need(r.n, 1); err != nil {
		return 0, err
	}
	return finiteValue(r.mean)
}

// Variance returns sum w (x - mean)^2 / sum w; InvalidInput for an empty state.
func (r *RunningWeighted[T]) Variance() (T, error) {
	if err := need(r.n, 1); err != nil {
		return 0, err
	}
	return finiteValue(T(r.m2 / r.sw))
}

// Reset makes the state empty.
func (r *RunningWeighted[T]) Reset() { *r = RunningWeighted[T]{} }

// RunningCovariance keeps covariance, correlation and the least-squares line of y on x for pairs.
type RunningCovariance[T Float] struct {
	n             uint64
	mx, my        T
	sxx, syy, sxy T
}

// NewRunningCovariance makes an empty state.
func NewRunningCovariance[T Float]() *RunningCovariance[T] { return &RunningCovariance[T]{} }

// Push adds the pair (x, y). InvalidInput for a nonfinite value.
func (r *RunningCovariance[T]) Push(x, y T) error {
	if err := finiteArg("x", x); err != nil {
		return err
	}
	if err := finiteArg("y", y); err != nil {
		return err
	}
	n := r.n + 1
	nf, err := countFloat[T](n)
	if err != nil {
		return err
	}
	dx, dy := T(x-r.mx), T(y-r.my)
	r.mx = T(r.mx + T(dx/nf))
	r.my = T(r.my + T(dy/nf))
	r.sxx = T(r.sxx + T(dx*T(x-r.mx)))
	r.syy = T(r.syy + T(dy*T(y-r.my)))
	r.sxy = T(r.sxy + T(dx*T(y-r.my)))
	r.n = n
	return nil
}

// Merge joins other into r.
func (r *RunningCovariance[T]) Merge(other *RunningCovariance[T]) error {
	if other.n == 0 {
		return nil
	}
	if r.n == 0 {
		*r = *other
		return nil
	}
	total := r.n + other.n
	n, err := countFloat[T](total)
	if err != nil {
		return err
	}
	na, err := countFloat[T](r.n)
	if err != nil {
		return err
	}
	nb, err := countFloat[T](other.n)
	if err != nil {
		return err
	}
	dx, dy := T(other.mx-r.mx), T(other.my-r.my)
	f := T(na * T(nb/n))
	r.sxx = T(T(r.sxx+other.sxx) + T(T(dx*dx)*f))
	r.syy = T(T(r.syy+other.syy) + T(T(dy*dy)*f))
	r.sxy = T(T(r.sxy+other.sxy) + T(T(dx*dy)*f))
	r.mx = T(r.mx + T(dx*T(nb/n)))
	r.my = T(r.my + T(dy*T(nb/n)))
	r.n = total
	return nil
}

// Count returns the number of pairs pushed.
func (r *RunningCovariance[T]) Count() uint64 { return r.n }

// Covariance returns the sample covariance (divisor n-1); InvalidInput for fewer than two pairs.
func (r *RunningCovariance[T]) Covariance() (T, error) {
	if err := need(r.n, 2); err != nil {
		return 0, err
	}
	nf, err := countFloat[T](r.n)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(r.sxy / T(nf-1)))
}

// Correlation returns the Pearson correlation in [-1, 1]; NoValue when x or y is constant.
func (r *RunningCovariance[T]) Correlation() (T, error) {
	if err := need(r.n, 2); err != nil {
		return 0, err
	}
	if r.sxx <= 0 || r.syy <= 0 {
		return 0, noValue("a correlation needs two inputs that vary")
	}
	c := T(r.sxy / T(sqrt(r.sxx)*sqrt(r.syy)))
	return finiteValue(fmax(fmin(c, 1), -1))
}

// Slope returns the slope of y on x; NoValue when x is constant.
func (r *RunningCovariance[T]) Slope() (T, error) {
	if err := need(r.n, 2); err != nil {
		return 0, err
	}
	if r.sxx <= 0 {
		return 0, noValue("a slope needs x values that vary")
	}
	return finiteValue(T(r.sxy / r.sxx))
}

// Intercept returns the intercept of the line of y on x.
func (r *RunningCovariance[T]) Intercept() (T, error) {
	s, err := r.Slope()
	if err != nil {
		return 0, err
	}
	return finiteValue(T(r.my - T(s*r.mx)))
}

// Reset makes the state empty.
func (r *RunningCovariance[T]) Reset() { *r = RunningCovariance[T]{} }

// ExponentialMoments keeps an exponentially weighted mean and variance.
type ExponentialMoments[T Float] struct {
	alpha, mean, variance T
	n                     uint64
}

// NewExponentialMoments makes an empty state; InvalidInput (alpha) unless 0 < alpha <= 1.
func NewExponentialMoments[T Float](alpha T) (*ExponentialMoments[T], error) {
	if !isFinite(alpha) || alpha <= 0 || alpha > 1 {
		return nil, invalid("alpha", "must be finite, above 0 and at most 1")
	}
	return &ExponentialMoments[T]{alpha: alpha}, nil
}

// Push adds one value. InvalidInput for a nonfinite value.
func (e *ExponentialMoments[T]) Push(x T) error {
	if err := finiteArg("x", x); err != nil {
		return err
	}
	n := e.n + 1
	if _, err := countFloat[T](n); err != nil {
		return err
	}
	if e.n == 0 {
		e.mean, e.variance = x, 0
	} else {
		d := T(x - e.mean)
		e.mean = T(e.mean + T(e.alpha*d))
		e.variance = T(T(1-e.alpha) * T(e.variance+T(T(e.alpha*d)*d)))
	}
	e.n = n
	return nil
}

// Count returns the number of values pushed.
func (e *ExponentialMoments[T]) Count() uint64 { return e.n }

// Mean returns the exponentially weighted mean; InvalidInput for an empty state.
func (e *ExponentialMoments[T]) Mean() (T, error) {
	if err := need(e.n, 1); err != nil {
		return 0, err
	}
	return finiteValue(e.mean)
}

// Variance returns the exponentially weighted variance; InvalidInput for an empty state.
func (e *ExponentialMoments[T]) Variance() (T, error) {
	if err := need(e.n, 1); err != nil {
		return 0, err
	}
	return finiteValue(e.variance)
}

// StandardDeviation returns the square root of Variance.
func (e *ExponentialMoments[T]) StandardDeviation() (T, error) {
	v, err := e.Variance()
	if err != nil {
		return 0, err
	}
	return sqrt(v), nil
}

// Reset makes the state empty, keeping alpha.
func (e *ExponentialMoments[T]) Reset() { e.n, e.mean, e.variance = 0, 0, 0 }

// PushSlice adds pairs in order. Lengths must match; a failing pair stops the
// call and earlier pairs remain in the state.
func (r *RunningCovariance[T]) PushSlice(xs, ys []T) error {
	if len(xs) != len(ys) {
		return invalid("y", "must have the length of x")
	}
	for i, x := range xs {
		if err := r.Push(x, ys[i]); err != nil {
			return err
		}
	}
	return nil
}

// PushSlice adds finite values in order. A failing value stops the call and
// earlier values remain in the state.
func (e *ExponentialMoments[T]) PushSlice(xs []T) error {
	for _, x := range xs {
		if err := e.Push(x); err != nil {
			return err
		}
	}
	return nil
}
