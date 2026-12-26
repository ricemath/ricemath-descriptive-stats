package stats

// TTestResult is the result of a t test. Statistic and DF have no unit; the
// estimate, standard error and interval ends have the unit of the data.
type TTestResult[T Float] struct {
	Statistic, DF              T
	PTwoSided, PLess, PGreater T
	Estimate, StandardError    T
	CILow, CIHigh              T
}

func tCheckConfidence[T Float](c T) error {
	if isFinite(c) && c > 0 && c < 1 {
		return nil
	}
	return invalid("confidence", "must be finite, above 0 and below 1")
}

func tCheckFinite[T Float](name string, v T) error {
	if isFinite(v) {
		return nil
	}
	return invalid(name, "must be finite")
}

func tCheckCount[T Float](name string, n int) (T, error) {
	if n < 2 {
		return 0, invalid(name, "has too few values (at least 2)")
	}
	c, ok := countOf[T](n)
	if !ok {
		return 0, invalid(name, "has too many values for this type")
	}
	return c, nil
}

func tCheckSD[T Float](name string, sd T) error {
	if isFinite(sd) && sd >= 0 {
		return nil
	}
	return invalid(name, "must be finite and not negative")
}

// tMeanVar returns the mean and the sample variance of n values; at(i) gives value i.
func tMeanVar[T Float](n int, at func(int) T, nf T) (mean, variance T) {
	var s sum[T]
	for i := 0; i < n; i++ {
		s.add(at(i))
	}
	m := s.value() / nf
	var q, c sum[T]
	for i := 0; i < n; i++ {
		d := at(i) - m
		q.add(d * d)
		c.add(d)
	}
	corr := c.value()
	return m, (q.value() - corr*corr/nf) / (nf - 1)
}

func tFinish[T Float](est, se, df, confidence, nullValue T) (TTestResult[T], error) {
	var zero TTestResult[T]
	t := (est - nullValue) / se
	if !isFinite(t) || !isFinite(df) || !isFinite(se) {
		return zero, noValue("the statistic is not finite")
	}
	half := 0.5 * studentTwoSidedP(t, df)
	var pLess, pGreater T
	if t < 0 {
		pLess, pGreater = half, 1-half
	} else {
		pLess, pGreater = 1-half, half
	}
	p2 := 2 * pGreater
	if pLess < pGreater {
		p2 = 2 * pLess
	}
	q := studentQuantile(df, confidence)
	return TTestResult[T]{
		Statistic: t, DF: df, PTwoSided: p2, PLess: pLess, PGreater: pGreater,
		Estimate: est, StandardError: se, CILow: est - q*se, CIHigh: est + q*se,
	}, nil
}

func tOneCore[T Float](mean, variance, n, mu0, confidence T) (TTestResult[T], error) {
	if variance <= 0 {
		return TTestResult[T]{}, noValue("the standard deviation is zero")
	}
	return tFinish(mean, sqrt(variance/n), n-1, confidence, mu0)
}

// TTestOneSample tests the mean of x against mu0 (Student t, df = n - 1).
// It needs at least 2 finite values and 0 < confidence < 1. It returns an
// InvalidInputError for bad input and a NoValueError when x has no spread.
func TTestOneSample[T Float](x []T, mu0, confidence T) (TTestResult[T], error) {
	n, err := checkData("x", x, 2)
	if err != nil {
		return TTestResult[T]{}, err
	}
	if err := tCheckFinite("mu0", mu0); err != nil {
		return TTestResult[T]{}, err
	}
	if err := tCheckConfidence(confidence); err != nil {
		return TTestResult[T]{}, err
	}
	m, v := tMeanVar(len(x), func(i int) T { return x[i] }, n)
	return tOneCore(m, v, n, mu0, confidence)
}

// TTestPaired tests the mean of x - y against 0. x and y must have the same length (at least 2).
func TTestPaired[T Float](x, y []T, confidence T) (TTestResult[T], error) {
	n, err := checkData("x", x, 2)
	if err != nil {
		return TTestResult[T]{}, err
	}
	if _, err := checkData("y", y, 2); err != nil {
		return TTestResult[T]{}, err
	}
	if len(x) != len(y) {
		return TTestResult[T]{}, invalid("y", "must have the length of x")
	}
	if err := tCheckConfidence(confidence); err != nil {
		return TTestResult[T]{}, err
	}
	m, v := tMeanVar(len(x), func(i int) T { return x[i] - y[i] }, n)
	return tOneCore(m, v, n, 0, confidence)
}

// TTestOneSampleFromSummary is TTestOneSample from the mean, the standard deviation and the count n (at least 2).
func TTestOneSampleFromSummary[T Float](mean, sd T, n int, mu0, confidence T) (TTestResult[T], error) {
	var zero TTestResult[T]
	if err := tCheckFinite("mean", mean); err != nil {
		return zero, err
	}
	if err := tCheckSD("sd", sd); err != nil {
		return zero, err
	}
	nf, err := tCheckCount[T]("n", n)
	if err != nil {
		return zero, err
	}
	if err := tCheckFinite("mu0", mu0); err != nil {
		return zero, err
	}
	if err := tCheckConfidence(confidence); err != nil {
		return zero, err
	}
	return tOneCore(mean, sd*sd, nf, mu0, confidence)
}

type tGroup[T Float] struct{ mean, variance, n T }

func tTwoCore[T Float](g1, g2 tGroup[T], v Variances, confidence T) (TTestResult[T], error) {
	if g1.variance <= 0 && g2.variance <= 0 {
		return TTestResult[T]{}, noValue("the standard deviation of every group is zero")
	}
	var se, df T
	if v == VariancesWelch {
		a, b := g1.variance/g1.n, g2.variance/g2.n
		s := a + b
		se, df = sqrt(s), s*s/(a*a/(g1.n-1)+b*b/(g2.n-1))
	} else {
		df = g1.n + g2.n - 2
		sp2 := ((g1.n-1)*g1.variance + (g2.n-1)*g2.variance) / df
		se = sqrt(sp2 * (1/g1.n + 1/g2.n))
	}
	return tFinish(g1.mean-g2.mean, se, df, confidence, 0)
}

// TTestTwoSample compares the means of x and y; v picks pooled or Welch variances.
// The estimate is mean(x) - mean(y).
func TTestTwoSample[T Float](x, y []T, v Variances, confidence T) (TTestResult[T], error) {
	var zero TTestResult[T]
	n1, err := checkData("x", x, 2)
	if err != nil {
		return zero, err
	}
	n2, err := checkData("y", y, 2)
	if err != nil {
		return zero, err
	}
	if err := tCheckConfidence(confidence); err != nil {
		return zero, err
	}
	m1, v1 := tMeanVar(len(x), func(i int) T { return x[i] }, n1)
	m2, v2 := tMeanVar(len(y), func(i int) T { return y[i] }, n2)
	return tTwoCore(tGroup[T]{m1, v1, n1}, tGroup[T]{m2, v2, n2}, v, confidence)
}

// TTestTwoSampleFromSummary is TTestTwoSample from the mean, standard deviation and count of each group.
func TTestTwoSampleFromSummary[T Float](mean1, sd1 T, n1 int, mean2, sd2 T, n2 int, v Variances, confidence T) (TTestResult[T], error) {
	var zero TTestResult[T]
	if err := tCheckFinite("mean1", mean1); err != nil {
		return zero, err
	}
	if err := tCheckSD("sd1", sd1); err != nil {
		return zero, err
	}
	a, err := tCheckCount[T]("n1", n1)
	if err != nil {
		return zero, err
	}
	if err := tCheckFinite("mean2", mean2); err != nil {
		return zero, err
	}
	if err := tCheckSD("sd2", sd2); err != nil {
		return zero, err
	}
	b, err := tCheckCount[T]("n2", n2)
	if err != nil {
		return zero, err
	}
	if err := tCheckConfidence(confidence); err != nil {
		return zero, err
	}
	return tTwoCore(tGroup[T]{mean1, sd1 * sd1, a}, tGroup[T]{mean2, sd2 * sd2, b}, v, confidence)
}

func tPooledParts[T Float](x, y []T) (diff, sp, n1, n2 T, err error) {
	if n1, err = checkData("x", x, 2); err != nil {
		return
	}
	if n2, err = checkData("y", y, 2); err != nil {
		return
	}
	m1, v1 := tMeanVar(len(x), func(i int) T { return x[i] }, n1)
	m2, v2 := tMeanVar(len(y), func(i int) T { return y[i] }, n2)
	sp2 := ((n1-1)*v1 + (n2-1)*v2) / (n1 + n2 - 2)
	if sp2 <= 0 {
		err = noValue("the pooled standard deviation is zero")
		return
	}
	return m1 - m2, sqrt(sp2), n1, n2, nil
}

// CohenD returns the standardized mean difference of x and y (pooled standard deviation). It has no unit.
func CohenD[T Float](x, y []T) (T, error) {
	diff, sp, _, _, err := tPooledParts(x, y)
	if err != nil {
		return 0, err
	}
	return diff / sp, nil
}

// HedgesG is CohenD with the small-sample correction 1 - 3 / (4 (n1 + n2) - 9).
func HedgesG[T Float](x, y []T) (T, error) {
	diff, sp, n1, n2, err := tPooledParts(x, y)
	if err != nil {
		return 0, err
	}
	return diff / sp * (1 - 3/(4*(n1+n2)-9)), nil
}
