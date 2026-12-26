package stats

// CentreKind names the center that Levene's test subtracts from each group.
type CentreKind int

const (
	// CentreMean uses the group mean (Levene).
	CentreMean CentreKind = iota
	// CentreMedian uses the group median (Brown-Forsythe).
	CentreMedian
	// CentreTrimmed uses the trimmed mean with the fraction in Centre.Trim.
	CentreTrimmed
)

// Centre picks the center of Levene's test. Trim is used only for CentreTrimmed
// (a fraction from 0 to below 1/2 cut at each end).
type Centre[T Float] struct {
	Kind CentreKind
	Trim T
}

// FTestResult is the result of the F test of two variances. All fields have no unit.
type FTestResult[T Float] struct {
	Statistic, DF1, DF2        T
	PLess, PGreater, PTwoSided T
}

// LeveneResult is the result of Levene's and the Brown-Forsythe test. All fields have no unit.
type LeveneResult[T Float] struct {
	Statistic, DF1, DF2, P T
}

// BartlettResult is the result of Bartlett's test. All fields have no unit.
type BartlettResult[T Float] struct {
	Statistic, DF, P T
}

func vtNum[T Float](n int) (T, error) {
	c, ok := countOf[T](n)
	if !ok {
		return 0, invalid("groups", "has too many values for this type")
	}
	return c, nil
}

func vtFTails[T Float](f, d1, d2 T) (lower, upper T) {
	if f <= 0 {
		return 0, 1
	}
	s := d2 + d1*f
	x, xc := d2/s, d1*f/s
	return incBeta(d1*0.5, d2*0.5, xc, x), incBeta(d2*0.5, d1*0.5, x, xc)
}

func vtChiSquareSF[T Float](x, df T) T {
	if x <= 0 {
		return 1
	}
	a, x := df*0.5, x*0.5
	front := exp(a*ln(x) - x - lnGamma(a))
	eps := epsilon[T]()
	if x < a+1 {
		term := 1 / a
		s := term
		var n T
		for range 100000 {
			n++
			term = term * x / (a + n)
			s += term
			if term <= eps*s {
				break
			}
		}
		return fmax(1-front*s, 0)
	}
	eval := func(terms int) T {
		k, _ := countOf[T](terms)
		t := x + k + k + 1 - a
		for k > 0 {
			j := k
			k--
			t = x + k + k + 1 - a - j*(j-a)/t
		}
		return front / t
	}
	terms := 16
	prev := eval(terms)
	for terms < 16384 {
		terms *= 2
		cur := eval(terms)
		settled := abs(cur-prev) <= 4*eps*abs(cur)
		prev = cur
		if settled {
			break
		}
	}
	return prev
}

// FTestVariances compares the variances of x and y (F = var(x) / var(y)).
// Each sample needs at least 2 finite values. It returns a NoValueError when
// the variance of y is zero.
func FTestVariances[T Float](x, y []T) (FTestResult[T], error) {
	var zero FTestResult[T]
	if _, err := checkData("x", x, 2); err != nil {
		return zero, err
	}
	if _, err := checkData("y", y, 2); err != nil {
		return zero, err
	}
	v1, err := Variance(x, BiasCorrected)
	if err != nil {
		return zero, err
	}
	v2, err := Variance(y, BiasCorrected)
	if err != nil {
		return zero, err
	}
	if v2 <= 0 {
		return zero, noValue("the variance of y is zero")
	}
	stat, err := finiteValue(v1 / v2)
	if err != nil {
		return zero, err
	}
	n1, err := vtNum[T](len(x))
	if err != nil {
		return zero, err
	}
	n2, err := vtNum[T](len(y))
	if err != nil {
		return zero, err
	}
	df1, df2 := n1-1, n2-1
	pl, pg := vtFTails(stat, df1, df2)
	return FTestResult[T]{stat, df1, df2, pl, pg, fmin(2*fmin(pl, pg), 1)}, nil
}

// leveneDeviations writes the absolute deviation from the center of each group into work.
func leveneDeviations[T Float](groups [][]T, center Centre[T], work []T) error {
	rest := work
	for _, g := range groups {
		slot := rest[:len(g)]
		rest = rest[len(g):]
		copy(slot, g)
		var c T
		var err error
		switch center.Kind {
		case CentreMean:
			c, err = Mean(slot)
		case CentreMedian:
			c, err = Median(slot)
		case CentreTrimmed:
			c, err = TrimmedMean(slot, center.Trim)
		default:
			err = invalid("center", "unknown center")
		}
		if err != nil {
			return err
		}
		for i := range slot {
			slot[i] = abs(slot[i] - c)
		}
	}
	return nil
}

// leveneStatistic computes the one-way F test on the deviations zs.
func leveneStatistic[T Float](groups [][]T, zs []T) (LeveneResult[T], error) {
	var zero LeveneResult[T]
	total := len(zs)
	n, err := vtNum[T](total)
	if err != nil {
		return zero, err
	}
	k, err := vtNum[T](len(groups))
	if err != nil {
		return zero, err
	}
	var grand sum[T]
	for _, z := range zs {
		grand.add(z)
	}
	zbar := grand.value() / n
	var between, within sum[T]
	rest := zs
	for _, g := range groups {
		slot := rest[:len(g)]
		rest = rest[len(g):]
		var s sum[T]
		for _, z := range slot {
			s.add(z)
		}
		var ni T
		ni, err = vtNum[T](len(g))
		if err != nil {
			return zero, err
		}
		zi := s.value() / ni
		between.add(ni * (zi - zbar) * (zi - zbar))
		for _, z := range slot {
			within.add((z - zi) * (z - zi))
		}
	}
	w := within.value()
	if w <= 0 {
		return zero, noValue("all Z values of each group are equal")
	}
	df1, df2 := k-1, n-k
	stat, err := finiteValue(df2 / df1 * between.value() / w)
	if err != nil {
		return zero, err
	}
	_, p := vtFTails(stat, df1, df2)
	return LeveneResult[T]{stat, df1, df2, p}, nil
}

// Levene runs Levene's test of equal variances on at least 2 groups of at
// least 2 finite values each. work holds the absolute deviations and needs N
// values (N is the total count); the function allocates nothing.
func Levene[T Float](groups [][]T, center Centre[T], work []T) (LeveneResult[T], error) {
	var zero LeveneResult[T]
	if len(groups) < 2 {
		return zero, invalid("groups", "needs at least 2 groups")
	}
	total := 0
	for _, g := range groups {
		if _, err := checkData("groups", g, 2); err != nil {
			return zero, err
		}
		total += len(g)
	}
	if len(work) < total {
		return zero, invalid("work", "is too short")
	}
	if err := leveneDeviations(groups, center, work[:total]); err != nil {
		return zero, err
	}
	return leveneStatistic(groups, work[:total])
}

// BrownForsythe is Levene with the median as the center. Use it for data with heavy tails or skew.
func BrownForsythe[T Float](groups [][]T, work []T) (LeveneResult[T], error) {
	return Levene(groups, Centre[T]{Kind: CentreMedian}, work)
}

func bartlettCore[T Float](k int, get func(int) (int, T, error)) (BartlettResult[T], error) {
	var zero BartlettResult[T]
	if k < 2 {
		return zero, invalid("groups", "needs at least 2 groups")
	}
	total := 0
	var pooled, logs, recips sum[T]
	for i := 0; i < k; i++ {
		ni, vi, err := get(i)
		if err != nil {
			return zero, err
		}
		nf, err := vtNum[T](ni)
		if err != nil {
			return zero, err
		}
		dfi := nf - 1
		total += ni
		pooled.add(dfi * vi)
		logs.add(dfi * ln(vi))
		recips.add(1 / dfi)
	}
	kf, err := vtNum[T](k)
	if err != nil {
		return zero, err
	}
	tf, err := vtNum[T](total)
	if err != nil {
		return zero, err
	}
	dfw := tf - kf
	numerator := dfw*ln(pooled.value()/dfw) - logs.value()
	correction := 1 + (recips.value()-1/dfw)/(3*(kf-1))
	stat, err := finiteValue(numerator / correction)
	if err != nil {
		return zero, err
	}
	stat = fmax(stat, 0)
	df := kf - 1
	return BartlettResult[T]{stat, df, vtChiSquareSF(stat, df)}, nil
}

// Bartlett runs Bartlett's test of equal variances on at least 2 groups of at
// least 2 finite values each. It returns a NoValueError when a group has zero variance.
func Bartlett[T Float](groups [][]T) (BartlettResult[T], error) {
	for _, g := range groups {
		if _, err := checkData("groups", g, 2); err != nil {
			return BartlettResult[T]{}, err
		}
	}
	return bartlettCore(len(groups), func(i int) (int, T, error) {
		g := groups[i]
		v, err := Variance(g, BiasCorrected)
		if err != nil {
			return 0, 0, err
		}
		if v <= 0 {
			return 0, 0, noValue("a group has zero variance")
		}
		return len(g), v, nil
	})
}

// BartlettFromSummary is Bartlett from the count and sample variance of each group.
// Each count is at least 2 and each variance is finite and above 0.
func BartlettFromSummary[T Float](n []int, variance []T) (BartlettResult[T], error) {
	if len(n) != len(variance) {
		return BartlettResult[T]{}, invalid("variance", "must have the length of n")
	}
	return bartlettCore(len(n), func(i int) (int, T, error) {
		ni, vi := n[i], variance[i]
		if ni < 2 {
			return 0, 0, invalid("n", "every size must be at least 2")
		}
		if !isFinite(vi) || vi <= 0 {
			return 0, 0, invalid("variance", "must be finite and above 0")
		}
		return ni, vi, nil
	})
}
