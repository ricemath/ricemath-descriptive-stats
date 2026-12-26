package stats

import "math"

// Variances selects how RatioOfMeans combines the variances of the two groups.
type Variances int

const (
	// VariancesPooled uses one pooled variance and df = n1 + n2 - 2.
	VariancesPooled Variances = iota
	// VariancesWelch uses separate variances and the Welch degrees of freedom.
	VariancesWelch
)

// RatioKind names the shape of the set of ratios that the t test does not refuse.
type RatioKind int

const (
	// RatioBounded means every r with Lower <= r <= Upper.
	RatioBounded RatioKind = iota
	// RatioOutside means every r with r <= Lower and every r with r >= Upper (Lower <= Upper).
	RatioOutside
	// RatioAtMost means every r with r <= Upper. Lower is NaN: that limit does not exist.
	RatioAtMost
	// RatioAtLeast means every r with r >= Lower. Upper is NaN: that limit does not exist.
	RatioAtLeast
	// RatioUnlimited means every ratio is accepted. Lower and Upper are NaN.
	RatioUnlimited
)

// RatioResult is the ratio of two means with the limits of Fieller's method.
// A limit that does not exist is NaN and Kind names the shape, so a reader
// never takes it for a number. Ratio, DF and TQuantile have no unit.
type RatioResult[T Float] struct {
	Ratio, DF, TQuantile T
	Kind                 RatioKind
	Lower, Upper         T
}

// HasLower reports whether the lower limit exists (it is then a finite number).
func (r RatioResult[T]) HasLower() bool { return !isNaN(r.Lower) }

// HasUpper reports whether the upper limit exists (it is then a finite number).
func (r RatioResult[T]) HasUpper() bool { return !isNaN(r.Upper) }

type ratioParts[T Float] struct{ mx, my, sx, sy, rho, df T }

func ratioRoots[T Float](a, b, c, rootD T) (small, large T) {
	q := b + rootD
	if b < 0 {
		q = b - rootD
	}
	if q == 0 {
		return 0, 0
	}
	r1, r2 := q/a, c/q
	if r1 <= r2 {
		return r1, r2
	}
	return r2, r1
}

func ratioFieller[T Float](p ratioParts[T], confidence T) (RatioResult[T], error) {
	nan := T(math.NaN())
	var zero RatioResult[T]
	if p.my == 0 {
		return zero, noValue("the mean of y is zero, so the ratio is not defined")
	}
	ratio := p.mx / p.my
	if !isFinite(ratio) {
		return zero, noValue("the ratio is not finite")
	}
	t := studentQuantile(p.df, confidence)
	if !isFinite(t) {
		return zero, noValue("the t quantile is not finite")
	}
	res := RatioResult[T]{Ratio: ratio, DF: p.df, TQuantile: t, Lower: nan, Upper: nan}
	if p.sx == 0 && p.sy == 0 {
		res.Kind, res.Lower, res.Upper = RatioBounded, ratio, ratio
		return res, nil
	}
	s := fmax(fmax(abs(p.mx), abs(p.my)), fmax(p.sx, p.sy))
	mx, my, sx, sy := p.mx/s, p.my/s, p.sx/s, p.sy/s
	c := p.rho * sx * sy
	t2 := t * t
	a := (my - t*sy) * (my + t*sy)
	b := mx*my - t2*c
	cc := (mx - t*sx) * (mx + t*sx)
	q := sx*sx*my*my - 2*c*mx*my + sy*sy*mx*mx
	det := (1 - p.rho) * (1 + p.rho) * sx * sx * sy * sy
	dh := q - t2*det
	switch {
	case a > 0:
		res.Kind = RatioBounded
		res.Lower, res.Upper = ratioRoots(a, b, cc, t*sqrt(fmax(dh, 0)))
	case a < 0:
		if dh <= 0 {
			res.Kind = RatioUnlimited
		} else {
			res.Kind = RatioOutside
			res.Lower, res.Upper = ratioRoots(a, b, cc, t*sqrt(dh))
		}
	case b > 0:
		res.Kind, res.Lower = RatioAtLeast, cc/(2*b)
	case b < 0:
		res.Kind, res.Upper = RatioAtMost, cc/(2*b)
	case cc <= 0:
		res.Kind = RatioUnlimited
	default:
		return zero, noValue("no ratio is accepted")
	}
	return res, nil
}

func ratioWelchDF[T Float](sx, syScaled, n1, n2 T) T {
	m := fmax(sx, syScaled)
	if m == 0 {
		return n1 + n2 - 2
	}
	u, w := sx/m, syScaled/m
	a, b := u*u, w*w
	tot := a + b
	wa, wb := a/tot, b/tot
	return 1 / (wa*wa/(n1-1) + wb*wb/(n2-1))
}

func ratioSummaryCore[T Float](m1, sd1, n1, m2, sd2, n2 T, v Variances, confidence T) (RatioResult[T], error) {
	var sx, sy, df T
	if v == VariancesWelch {
		sx, sy = sd1/sqrt(n1), sd2/sqrt(n2)
		if m2 == 0 {
			df = n1 + n2 - 2
		} else {
			df = ratioWelchDF(sx, abs(m1/m2)*sy, n1, n2)
		}
	} else {
		df = n1 + n2 - 2
		m := fmax(sd1, sd2)
		var sp T
		if m != 0 {
			u, w := sd1/m, sd2/m
			sp = m * sqrt(((n1-1)*u*u+(n2-1)*w*w)/df)
		}
		sx, sy = sp/sqrt(n1), sp/sqrt(n2)
	}
	return ratioFieller(ratioParts[T]{mx: m1, my: m2, sx: sx, sy: sy, df: df}, confidence)
}

func ratioMeanSD[T Float](v []T, n T) (mean, sd T) {
	var s sum[T]
	for _, a := range v {
		s.add(a)
	}
	m := s.value() / n
	var q, c sum[T]
	for _, a := range v {
		q.add((a - m) * (a - m))
		c.add(a - m)
	}
	corr := c.value()
	return m, sqrt(fmax((q.value()-corr*corr/n)/(n-1), 0))
}

func checkRatioConfidence[T Float](c T) error {
	if isFinite(c) && c > 0 && c < 1 {
		return nil
	}
	return invalid("confidence", "must be finite, above 0 and below 1")
}

func checkRatioCount[T Float](name string, n int) (T, error) {
	if n < 2 {
		return 0, invalid(name, "has too few values (at least 2)")
	}
	c, ok := countOf[T](n)
	if !ok {
		return 0, invalid(name, "has too many values for this type")
	}
	return c, nil
}

// RatioOfMeans returns mean(x)/mean(y) with Fieller's limits at confidence
// (above 0 and below 1). The limits are the ratios r for which the t test of
// mean(x) - r mean(y) = 0 is not refused. Kind says the shape; a limit that
// does not exist is NaN. Errors: InvalidInput for x, y (fewer than 2 values,
// not finite) and confidence; NoValue when the mean of y is zero.
func RatioOfMeans[T Float](x, y []T, v Variances, confidence T) (RatioResult[T], error) {
	n1, err := checkData("x", x, 2)
	if err != nil {
		return RatioResult[T]{}, err
	}
	n2, err := checkData("y", y, 2)
	if err != nil {
		return RatioResult[T]{}, err
	}
	err = checkRatioConfidence(confidence)
	if err != nil {
		return RatioResult[T]{}, err
	}
	m1, s1 := ratioMeanSD(x, n1)
	m2, s2 := ratioMeanSD(y, n2)
	return ratioSummaryCore(m1, s1, n1, m2, s2, n2, v, confidence)
}

// RatioOfMeansFromSummary is RatioOfMeans from the mean, standard deviation
// (divisor n - 1) and count of each group.
func RatioOfMeansFromSummary[T Float](mean1, sd1 T, n1 int, mean2, sd2 T, n2 int, v Variances, confidence T) (RatioResult[T], error) {
	for _, c := range []struct {
		name string
		v    T
		sd   bool
	}{{"mean1", mean1, false}, {"sd1", sd1, true}} {
		if err := checkRatioValue(c.name, c.v, c.sd); err != nil {
			return RatioResult[T]{}, err
		}
	}
	a, err := checkRatioCount[T]("n1", n1)
	if err != nil {
		return RatioResult[T]{}, err
	}
	err = checkRatioValue("mean2", mean2, false)
	if err != nil {
		return RatioResult[T]{}, err
	}
	err = checkRatioValue("sd2", sd2, true)
	if err != nil {
		return RatioResult[T]{}, err
	}
	b, err := checkRatioCount[T]("n2", n2)
	if err != nil {
		return RatioResult[T]{}, err
	}
	err = checkRatioConfidence(confidence)
	if err != nil {
		return RatioResult[T]{}, err
	}
	return ratioSummaryCore(mean1, sd1, a, mean2, sd2, b, v, confidence)
}

func checkRatioValue[T Float](name string, v T, sd bool) error {
	if sd {
		if isFinite(v) && v >= 0 {
			return nil
		}
		return invalid(name, "must be finite and not negative")
	}
	if isFinite(v) {
		return nil
	}
	return invalid(name, "must be finite")
}

// RatioOfMeansPaired is RatioOfMeans for paired samples: the variances and the
// covariance come from the pairs and df = n - 1.
func RatioOfMeansPaired[T Float](x, y []T, confidence T) (RatioResult[T], error) {
	n, err := checkData("x", x, 2)
	if err != nil {
		return RatioResult[T]{}, err
	}
	_, err = checkData("y", y, 2)
	if err != nil {
		return RatioResult[T]{}, err
	}
	if len(x) != len(y) {
		return RatioResult[T]{}, invalid("y", "must have the length of x")
	}
	err = checkRatioConfidence(confidence)
	if err != nil {
		return RatioResult[T]{}, err
	}
	mx, sdx := ratioMeanSD(x, n)
	my, sdy := ratioMeanSD(y, n)
	var cov sum[T]
	for i := range x {
		cov.add((x[i] - mx) * (y[i] - my))
	}
	var rho T
	if sdx > 0 && sdy > 0 {
		rho = fmax(-1, fmin(1, cov.value()/(n-1)/sdx/sdy))
	}
	rn := sqrt(n)
	return ratioFieller(ratioParts[T]{mx: mx, my: my, sx: sdx / rn, sy: sdy / rn, rho: rho, df: n - 1}, confidence)
}
