package stats

import "math"

// AnovaResult is the result of a one-way analysis of variance. Sums of
// squares and mean squares have the squared unit of the data; the degrees of
// freedom, F, the p-value and the effect sizes have no unit.
type AnovaResult[T Float] struct {
	SSBetween, SSWithin, SSTotal T
	DFBetween, DFWithin          T
	MSBetween, MSWithin          T
	F, PValue                    T
	EtaSquared, OmegaSquared     T
}

// KruskalWallisResult is the result of the Kruskal-Wallis test. H, DF, the
// p-value and the tie correction have no unit.
type KruskalWallisResult[T Float] struct {
	H, DF, PValue, TieCorrection T
}

func anovaCheckGroups[T Float](groups [][]T) (total int, err error) {
	if len(groups) < 2 {
		return 0, invalid("groups", "needs at least 2 groups")
	}
	for _, g := range groups {
		if len(g) == 0 {
			return 0, invalid("groups", "a group is empty")
		}
		if _, e := checkData("groups", g, 1); e != nil {
			return 0, e
		}
		total += len(g)
	}
	return total, nil
}

func anovaShiftMean[T Float](g []T, shift T, n T) T {
	var s sum[T]
	for _, v := range g {
		s.add(v - shift)
	}
	rough := s.value() / n
	var c sum[T]
	for _, v := range g {
		c.add(v - shift - rough)
	}
	return rough + c.value()/n
}

// AnovaOneWay runs a one-way analysis of variance on at least 2 groups of
// finite values. Each group is non-empty and there are more values than
// groups. It returns an InvalidInputError for bad groups and a NoValueError
// when all values are equal.
func AnovaOneWay[T Float](groups [][]T) (AnovaResult[T], error) {
	var zero AnovaResult[T]
	total, err := anovaCheckGroups(groups)
	if err != nil {
		return zero, err
	}
	k := len(groups)
	if total <= k {
		return zero, invalid("groups", "needs more values than groups")
	}
	nAll, ok := countOf[T](total)
	if !ok {
		return zero, invalid("groups", "has too many values")
	}
	shift := groups[0][0]
	var s sum[T]
	for _, g := range groups {
		for _, v := range g {
			s.add(v - shift)
		}
	}
	rough := s.value() / nAll
	var fix sum[T]
	for _, g := range groups {
		for _, v := range g {
			fix.add(v - shift - rough)
		}
	}
	grand := rough + fix.value()/nAll
	var ssb, ssw sum[T]
	for _, g := range groups {
		n, _ := countOf[T](len(g))
		meanI := anovaShiftMean(g, shift, n)
		var q sum[T]
		for _, v := range g {
			d := v - shift - meanI
			q.add(d * d)
		}
		ssw.add(q.value())
		diff := meanI - grand
		ssb.add(n * diff * diff)
	}
	return anovaFinish(ssb.value(), ssw.value(), k, total)
}

// anovaSummaryCheck validates the summary slices and returns the total count.
func anovaSummaryCheck[T Float](n []int, mean, sd []T) (int, error) {
	k := len(n)
	if k < 2 {
		return 0, invalid("n", "needs at least 2 groups, each with a value")
	}
	for _, c := range n {
		if c <= 0 {
			return 0, invalid("n", "needs at least 2 groups, each with a value")
		}
	}
	if _, err := checkData("mean", mean, 1); err != nil {
		return 0, err
	}
	if len(mean) != k {
		return 0, invalid("mean", "must have the same length as n")
	}
	if _, err := checkData("sd", sd, 1); err != nil {
		return 0, err
	}
	if len(sd) != k {
		return 0, invalid("sd", "must match n in length and be at least 0")
	}
	for _, s := range sd {
		if s < 0 {
			return 0, invalid("sd", "must match n in length and be at least 0")
		}
	}
	total := 0
	for _, c := range n {
		if total+c < total {
			return 0, invalid("n", "sum overflows")
		}
		total += c
	}
	if total <= k {
		return 0, invalid("n", "needs more values than groups")
	}
	return total, nil
}

// AnovaOneWayFromSummary is AnovaOneWay from the count, mean and standard
// deviation of each group. The three slices have the same length (at least 2).
func AnovaOneWayFromSummary[T Float](n []int, mean, sd []T) (AnovaResult[T], error) {
	var zero AnovaResult[T]
	k := len(n)
	total, err := anovaSummaryCheck(n, mean, sd)
	if err != nil {
		return zero, err
	}
	nAll, ok := countOf[T](total)
	if !ok {
		return zero, invalid("n", "has too many values")
	}
	shift := mean[0]
	var w sum[T]
	for i, c := range n {
		cf, ok := countOf[T](c)
		if !ok {
			return zero, invalid("n", "too large")
		}
		w.add(cf * (mean[i] - shift))
	}
	grand := w.value() / nAll
	var ssb, ssw sum[T]
	for i, c := range n {
		cf, _ := countOf[T](c)
		diff := (mean[i] - shift) - grand
		ssb.add(cf * diff * diff)
		ssw.add((cf - 1) * sd[i] * sd[i])
	}
	return anovaFinish(ssb.value(), ssw.value(), k, total)
}

func anovaFinish[T Float](ssb, ssw T, k, total int) (AnovaResult[T], error) {
	var zero AnovaResult[T]
	dfb, ok1 := countOf[T](k - 1)
	dfw, ok2 := countOf[T](total - k)
	if !ok1 || !ok2 {
		return zero, invalid("groups", "has too many values for this type")
	}
	var err error
	if ssb, err = finiteValue(ssb); err != nil {
		return zero, err
	}
	if ssw, err = finiteValue(ssw); err != nil {
		return zero, err
	}
	sst, err := finiteValue(ssb + ssw)
	if err != nil {
		return zero, err
	}
	if sst == 0 {
		return zero, noValue("all values are equal")
	}
	msb, msw := ssb/dfb, ssw/dfw
	var f T
	var p float64
	if ssw == 0 {
		f = T(math.Inf(1))
	} else {
		f = msb / msw
		if p, err = anovaFSF(float64(f), float64(dfb), float64(dfw)); err != nil {
			return zero, err
		}
	}
	if !isFinite(msb) || !isFinite(msw) {
		return zero, noValue("the result is not a finite value of the type")
	}
	return AnovaResult[T]{
		SSBetween: ssb, SSWithin: ssw, SSTotal: sst, DFBetween: dfb, DFWithin: dfw,
		MSBetween: msb, MSWithin: msw, F: f, PValue: T(math.Min(math.Max(p, 0), 1)),
		EtaSquared: ssb / sst, OmegaSquared: (ssb - dfb*msw) / (sst + msw),
	}, nil
}

func anovaFSF(f, d1, d2 float64) (float64, error) {
	if f <= 0 {
		return 1, nil
	}
	if math.IsInf(f, 0) || math.IsNaN(f) {
		return 0, nil
	}
	a, b := d2*0.5, d1*0.5
	scale := d2 + d1*f
	x, y := d2/scale, d1*f/scale
	if x < (a+1)/(a+b+2) {
		return betaLower(a, b, x)
	}
	v, err := betaLower(b, a, y)
	return 1 - v, err
}

func anovaChiSquareSF(h, df float64) (float64, error) {
	if h <= 0 {
		return 1, nil
	}
	if math.IsInf(h, 0) || math.IsNaN(h) {
		return 0, nil
	}
	a, x := df*0.5, h*0.5
	lg, _ := math.Lgamma(a)
	prefix := math.Exp(a*math.Log(x) - x - lg)
	const eps = 0x1p-52
	if x < a+1 {
		term, s, den := 1/a, 1/a, a
		for range 100000 {
			den++
			term *= x / den
			s += term
			if math.Abs(term) <= math.Abs(s)*eps*0.25 {
				return math.Min(math.Max(1-prefix*s, 0), 1), nil
			}
		}
	} else {
		tiny := 0x1p-1022 / eps
		b := x + 1 - a
		c := 1 / tiny
		d := 1 / b
		frac := d
		for i := 1; i < 100000; i++ {
			fi := float64(i)
			an := -fi * (fi - a)
			b += 2
			d = an*d + b
			if math.Abs(d) < tiny {
				d = tiny
			}
			c = b + an/c
			if math.Abs(c) < tiny {
				c = tiny
			}
			d = 1 / d
			delta := d * c
			frac *= delta
			if math.Abs(delta-1) <= 4*eps {
				return math.Min(math.Max(prefix*frac, 0), 1), nil
			}
		}
	}
	return 0, noValue("incomplete gamma did not converge")
}

// kruskalBetween returns the weighted squared deviation of the group rank means.
func kruskalBetween[T Float](groups [][]T, ranks []T, mid T) T {
	var acc sum[T]
	start := 0
	for _, g := range groups {
		var s sum[T]
		for _, r := range ranks[start : start+len(g)] {
			s.add(r)
		}
		start += len(g)
		nf, _ := countOf[T](len(g))
		dev := s.value()/nf - mid
		acc.add(nf * dev * dev)
	}
	return acc.value()
}

// KruskalWallis runs the Kruskal-Wallis rank test on at least 2 non-empty
// groups of finite values. scratch needs 2 N values and order needs N
// indexes (N is the total count); the function allocates nothing for them.
// It returns an InvalidInputError for bad input and a NoValueError when all
// values are equal.
func KruskalWallis[T Float](groups [][]T, scratch []T, order []int) (KruskalWallisResult[T], error) {
	var zero KruskalWallisResult[T]
	total, err := anovaCheckGroups(groups)
	if err != nil {
		return zero, err
	}
	nAll, ok := countOf[T](total)
	if !ok {
		return zero, invalid("groups", "has too many values")
	}
	kf, ok := countOf[T](len(groups))
	if !ok {
		return zero, invalid("groups", "has too many groups")
	}
	if err := checkLen("scratch", len(scratch), 2*total); err != nil {
		return zero, err
	}
	if err := checkLen("order", len(order), total); err != nil {
		return zero, err
	}
	pooled, ranks := scratch[:total], scratch[total:2*total]
	at := 0
	for _, g := range groups {
		copy(pooled[at:], g)
		at += len(g)
	}
	if err := Rank(pooled, TieMethodAverage, order, ranks); err != nil {
		return zero, err
	}
	mid := (nAll + 1) * 0.5
	var spread sum[T]
	for _, r := range ranks {
		d := r - mid
		spread.add(d * d)
	}
	den := spread.value()
	if den == 0 {
		return zero, noValue("all values are equal")
	}
	acc := kruskalBetween(groups, ranks, mid)
	h, err := finiteValue((nAll - 1) * acc / den)
	if err != nil {
		return zero, err
	}
	df := kf - 1
	p, err := anovaChiSquareSF(float64(h), float64(df))
	if err != nil {
		return zero, err
	}
	return KruskalWallisResult[T]{H: h, DF: df, PValue: T(p), TieCorrection: den / (nAll * (nAll*nAll - 1) / 12)}, nil
}
