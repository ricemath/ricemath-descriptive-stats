package stats

import (
	"math"
	"math/bits"
	"slices"
)

// The tests of this file compare empirical distribution functions:
// Kolmogorov-Smirnov, Kuiper and Anderson-Darling. A large statistic means
// disagreement. Equal values are ties. The data rules, TestResult, Method and
// the error names are those of MannWhitney. A one-sample test of a model whose
// parameters were fitted to the same data gives p-values that are too large.
// The p-values of the limit laws and of the Anderson-Darling functions are
// computed in float64 inside the function and converted to T at the end; the
// results have no unit. Counts of pairs use uint64 and need m n below 2^62.

// AdKSampleResult is the result of AndersonDarlingKSample.
type AdKSampleResult[T Float] struct {
	// Statistic is the Anderson-Darling statistic of the samples.
	Statistic T
	// Mean is the mean of the statistic under the null hypothesis (k - 1).
	Mean T
	// Variance is the variance of the statistic under the null hypothesis.
	Variance T
	// PValue is the approximate p-value.
	PValue T
}

func clamp01[T Float](v T) T { return fmin(fmax(v, 0), 1) }

func ecdfSeries[T Float](term func(T) T, alternate bool) T {
	var s T
	j, sign := T(1), T(1)
	for range 10_000 {
		t := term(j)
		s += T(sign * t)
		if abs(t) <= T(epsilon[T]()*abs(s)) {
			break
		}
		if alternate {
			sign = -sign
		}
		j++
	}
	return s
}

func checkX[T Float](x T) error {
	if isFinite(x) && x >= 0 {
		return nil
	}
	return invalid("x", "must be finite and at least 0")
}

// KolmogorovSF returns the upper tail P(K > x) of the Kolmogorov limit law
// (no unit). InvalidInputError names x when x is negative or not finite.
func KolmogorovSF[T Float](x T) (T, error) {
	if err := checkX(x); err != nil {
		return 0, err
	}
	if x == 0 {
		return 1, nil
	}
	x2 := T(x * x)
	if x >= 1 {
		s := ecdfSeries(func(j T) T { return exp(T(T(T(-2*j)*j) * x2)) }, true)
		return clamp01(T(2 * s)), nil
	}
	pi := T(math.Pi)
	first := exp(T(T(-pi*pi) / T(8*x2)))
	if first == 0 {
		return 1, nil
	}
	s := ecdfSeries(func(j T) T {
		o := T(2*j) - 1
		return exp(T(T(T(-o*o)*pi)*pi) / T(8*x2))
	}, false)
	return clamp01(1 - T(T(sqrt(T(2*pi))/x)*s)), nil
}

// KuiperSF returns the upper tail P(V > x) of the Kuiper limit law (no unit).
// InvalidInputError names x when x is negative or not finite.
func KuiperSF[T Float](x T) (T, error) {
	if err := checkX(x); err != nil {
		return 0, err
	}
	if x == 0 {
		return 1, nil
	}
	x2 := T(x * x)
	if x >= 1 {
		s := ecdfSeries(func(j T) T {
			return T(T(T(T(4*j)*j)*x2)-1) * exp(T(T(T(-2*j)*j)*x2))
		}, false)
		return clamp01(T(2 * s)), nil
	}
	pi := T(math.Pi)
	first := exp(T(T(-pi*pi) / T(2*x2)))
	if first == 0 {
		return 1, nil
	}
	s := ecdfSeries(func(j T) T { return T(T(j*j) * exp(T(T(T(-pi*pi)*j)*j)/T(2*x2))) }, false)
	return clamp01(1 - T(T(T(sqrt(T(2*pi))*pi)*pi)/T(x2*x))*s), nil
}

func prepareCDF[T Float](u []T) (T, error) {
	n, err := checkData("cdf_values", u, 1)
	if err != nil {
		return 0, err
	}
	for _, v := range u {
		if isNaN(v) || v < 0 || v > 1 {
			return 0, invalid("cdf_values", "every value must be from 0 to 1")
		}
	}
	slices.SortFunc(u, totalCmp[T])
	return n, nil
}

func oneSampleD[T Float](u []T, n T) (dp, dm T) {
	var i T
	for _, v := range u {
		dm = fmax(dm, v-T(i/n))
		i++
		dp = fmax(dp, T(i/n)-v)
	}
	return dp, dm
}

func matrixLen(k int) int {
	m := max(k*2-1, 0)
	return m * m * 3
}

// KSOneSampleWorkLen returns the scratch length that KSOneSample needs with
// MethodExact for n values (the upper bound 3 (2n - 1)^2).
func KSOneSampleWorkLen(n int) int { return matrixLen(n) }

// KSOneSample tests values of a model CDF against the uniform law on [0, 1].
// cdfValues holds F(x_i) of each observation and is sorted in place. The
// statistic is D = max(D+, D-). MethodAsymptotic needs no scratch;
// MethodExact needs 3 (2k - 1)^2 entries with k = floor(n D) + 1.
// InvalidInputError names cdf_values or scratch.
func KSOneSample[T Float](cdfValues []T, method Method, scratch []T) (TestResult[T], error) {
	n, err := prepareCDF(cdfValues)
	if err != nil {
		return TestResult[T]{}, err
	}
	dp, dm := oneSampleD(cdfValues, n)
	d := fmax(dp, dm)
	var p T
	if method == MethodAsymptotic {
		p, err = KolmogorovSF(T(sqrt(n) * d))
	} else {
		p, err = KolmogorovExactSF(len(cdfValues), d, scratch)
	}
	if err != nil {
		return TestResult[T]{}, err
	}
	return TestResult[T]{Statistic: d, PValue: p}, nil
}

// KolmogorovExactSF returns P(D_n > d) for the one-sample statistic D_n of n
// values under the null hypothesis (no unit), by a power of a matrix.
// scratch needs 3 (2k - 1)^2 entries with k = floor(n d) + 1.
// InvalidInputError names n, d or scratch.
func KolmogorovExactSF[T Float](length int, d T, scratch []T) (T, error) {
	if length == 0 {
		return 0, invalid("n", "must be at least 1")
	}
	n, ok := countOf[T](length)
	if !ok {
		return 0, invalid("n", "is too large for this type")
	}
	if !isFinite(d) || d < 0 {
		return 0, invalid("d", "must be finite and at least 0")
	}
	if d >= 1 {
		return 0, nil
	}
	nd := T(n * d)
	k, kf := 1, T(1)
	for k < length && kf <= nd {
		k++
		kf++
	}
	size := 2*k - 1
	sq := size * size
	if err := checkLen("scratch", len(scratch), matrixLen(k)); err != nil {
		return 0, err
	}
	h := kf - nd
	base, acc, tmp := scratch[:sq], scratch[sq:2*sq], scratch[2*sq:3*sq]
	buildH(base, size, h)
	accExp := matPow(base, acc, tmp, size, length)
	kk := toF64(acc[(k-1)*size+(k-1)])
	if kk <= 0 {
		return 1, nil
	}
	// n!/n^n by logs: ln n! - n ln n.
	nf := toF64(n)
	lnScale := lnGamma(nf+1) - nf*math.Log(nf)
	lnP := lnScale + math.Log(kk) + accExp*math.Ln2
	below := math.Exp(lnP)
	return clamp01(T(1 - below)), nil
}

// matPow leaves base^length in acc and returns its binary exponent scale.
func matPow[T Float](base, acc, tmp []T, size, length int) float64 {
	baseExp, accExp := 0.0, 0.0
	first := true
	for e := length; e > 0; {
		if e&1 == 1 {
			if first {
				copy(acc, base)
				accExp = baseExp
				first = false
			} else {
				matmul(acc, base, tmp, size)
				accExp += baseExp + normalize(tmp)
				copy(acc, tmp)
			}
		}
		e >>= 1
		if e > 0 {
			matmul(base, base, tmp, size)
			baseExp = 2*baseExp + normalize(tmp)
			copy(base, tmp)
		}
	}
	return accExp
}

func countF64(t int) float64 {
	v, ok := countOf[float64](t)
	if !ok {
		return math.MaxFloat64
	}
	return v
}

func buildH[T Float](hm []T, size int, h T) {
	// 1/(i-j+1)! for i-j+1 >= 0, else 0.
	for i := range size {
		for j := range size {
			v := 0.0
			if i+1 >= j {
				v = 1.0
				for t := 1; t <= i+1-j; t++ {
					v /= countF64(t)
				}
			}
			hm[i*size+j] = T(v)
		}
	}
	hf := toF64(h)
	// Row i (1-based): subtract h^i / i! from element (i, 1).
	pow := 1.0
	for i := 1; i <= size; i++ {
		pow = float64(pow*hf) / countF64(i)
		hm[(i-1)*size] = T(toF64(hm[(i-1)*size]) - pow)
	}
	// Column j: subtract h^(size+1-j)/(size+1-j)! from element (size, j).
	for j := 1; j <= size; j++ {
		e := size + 1 - j
		term := 1.0
		for t := 1; t <= e; t++ {
			term = float64(term*hf) / countF64(t)
		}
		hm[(size-1)*size+(j-1)] = T(toF64(hm[(size-1)*size+(j-1)]) - term)
	}
	g := 2*hf - 1
	if g > 0 {
		term := 1.0
		for t := 1; t <= size; t++ {
			term = float64(term*g) / countF64(t)
		}
		hm[(size-1)*size] = T(toF64(hm[(size-1)*size]) + term)
	}
}

func matmul[T Float](a, b, out []T, size int) {
	for i := range size {
		for j := range size {
			var s sum[T]
			for t := range size {
				s.add(T(a[i*size+t] * b[t*size+j]))
			}
			out[i*size+j] = s.value()
		}
	}
}

func normalize[T Float](m []T) float64 {
	mx := 0.0
	for _, v := range m {
		mx = math.Max(mx, math.Abs(toF64(v)))
	}
	if mx == 0 {
		return 0
	}
	_, e := math.Frexp(mx)
	for i, v := range m {
		m[i] = T(math.Ldexp(toF64(v), -e))
	}
	return float64(e)
}

// twoSampleWalk returns max(up, down), up and down of the scaled difference of
// two sorted samples: up = max(i n - j m), down = max(j m - i n).
func twoSampleWalk[T Float](xs, ys []T) (uint64, uint64, uint64) {
	m, n := uint64(len(xs)), uint64(len(ys))
	i, j := 0, 0
	var up, down uint64
	for i < len(xs) || j < len(ys) {
		var t T
		switch {
		case i < len(xs) && j < len(ys):
			t = fmin(xs[i], ys[j])
		case i < len(xs):
			t = xs[i]
		default:
			t = ys[j]
		}
		for i < len(xs) && xs[i] == t {
			i++
		}
		for j < len(ys) && ys[j] == t {
			j++
		}
		a, b := uint64(i)*n, uint64(j)*m
		if a > b {
			up = max(up, a-b)
		}
		if b > a {
			down = max(down, b-a)
		}
	}
	return max(up, down), up, down
}

func loadTwo[T Float](x, y, scratch []T, extra int) (xs, ys []T, m, n T, err error) {
	if m, err = checkData("x", x, 1); err != nil {
		return
	}
	if n, err = checkData("y", y, 1); err != nil {
		return
	}
	if hi, _ := bits.Mul64(uint64(len(x)), uint64(len(y))); hi != 0 || uint64(len(x))*uint64(len(y)) >= 1<<62 {
		err = invalid("x", "has too many values for this count")
		return
	}
	if err = checkLen("scratch", len(scratch), len(x)+len(y)+extra); err != nil {
		return
	}
	xs, ys = scratch[:len(x)], scratch[len(x):len(x)+len(y)]
	copy(xs, x)
	copy(ys, y)
	slices.SortFunc(xs, totalCmp[T])
	slices.SortFunc(ys, totalCmp[T])
	return
}

// KSTwoSample tests whether two samples come from the same distribution. The
// statistic is D = max |F_x - F_y|. MethodAsymptotic needs len(x)+len(y)
// scratch entries; MethodExact needs len(x)+2 len(y)+1 and no pooled ties.
// InvalidInputError names x, y, scratch or method.
func KSTwoSample[T Float](x, y []T, method Method, scratch []T) (TestResult[T], error) {
	extra := 0
	if method == MethodExact {
		extra = len(y) + 1
	}
	xs, ys, m, n, err := loadTwo(x, y, scratch, extra)
	if err != nil {
		return TestResult[T]{}, err
	}
	c, _, _ := twoSampleWalk(xs, ys)
	d := T(float64(c)) / T(m*n)
	var p T
	if method == MethodAsymptotic {
		p, err = KolmogorovSF(T(sqrt(T(T(m*n)/T(m+n))) * d))
		if err != nil {
			return TestResult[T]{}, err
		}
	} else {
		total, err := exactOrders[T](len(x), len(y))
		if err != nil {
			return TestResult[T]{}, err
		}
		if tieBetween(xs, ys) {
			return TestResult[T]{}, invalid("method", "exact tests require no pooled ties")
		}
		row := scratch[len(x)+len(y) : len(x)+2*len(y)+1]
		inside := countInside(len(x), len(y), c, row)
		p = T(total-inside) / total
	}
	return TestResult[T]{Statistic: d, PValue: p}, nil
}

func tieBetween[T Float](xs, ys []T) bool {
	dup := func(s []T) bool {
		for i := 1; i < len(s); i++ {
			if s[i-1] == s[i] {
				return true
			}
		}
		return false
	}
	if dup(xs) || dup(ys) {
		return true
	}
	for _, a := range xs {
		for _, b := range ys {
			if a == b {
				return true
			}
		}
	}
	return false
}

func countInside[T Float](m, n int, c uint64, row []T) T {
	mu, nu := uint64(max(m, 0)), uint64(max(n, 0))
	for i := 0; i <= m; i++ {
		for j := 0; j <= n; j++ {
			a, b := uint64(i)*nu, uint64(j)*mu
			diff := a - b
			if b > a {
				diff = b - a
			}
			inside := diff < c
			var up, left T
			if i > 0 {
				up = row[j]
			}
			if j > 0 {
				left = row[j-1]
			}
			var v T
			switch {
			case i == 0 && j == 0:
				v = 1
			case inside:
				v = up + left
			}
			row[j] = v
		}
	}
	return row[n]
}

func exactOrders[T Float](m, n int) (T, error) {
	bad := invalid("method", "exact null counts exceed the type's limit")
	mant := 53
	if is32[T]() {
		mant = 24
	}
	limit := uint64(1) << (mant - 2)
	count := uint64(1)
	for i := 1; i <= m; i++ {
		hi, lo := bits.Mul64(count, uint64(max(n+i, 0)))
		if hi != 0 {
			return 0, bad
		}
		count = lo / uint64(i)
		if count > limit {
			return 0, bad
		}
	}
	return T(float64(count)), nil
}

// KuiperOneSample tests values of a model CDF against the uniform law on
// [0, 1] with V = D+ + D-. cdfValues is sorted in place.
// InvalidInputError names cdf_values.
func KuiperOneSample[T Float](cdfValues []T) (TestResult[T], error) {
	n, err := prepareCDF(cdfValues)
	if err != nil {
		return TestResult[T]{}, err
	}
	dp, dm := oneSampleD(cdfValues, n)
	v := dp + dm
	p, err := KuiperSF(T(sqrt(n) * v))
	if err != nil {
		return TestResult[T]{}, err
	}
	return TestResult[T]{Statistic: v, PValue: p}, nil
}

// KuiperTwoSample tests whether two samples come from the same distribution
// with V = D+ + D-. scratch needs len(x)+len(y) entries.
// InvalidInputError names x, y or scratch.
func KuiperTwoSample[T Float](x, y, scratch []T) (TestResult[T], error) {
	xs, ys, m, n, err := loadTwo(x, y, scratch, 0)
	if err != nil {
		return TestResult[T]{}, err
	}
	_, up, down := twoSampleWalk(xs, ys)
	v := T(float64(up+down)) / T(m*n)
	p, err := KuiperSF(T(sqrt(T(T(m*n)/T(m+n))) * v))
	if err != nil {
		return TestResult[T]{}, err
	}
	return TestResult[T]{Statistic: v, PValue: p}, nil
}

func csqrt(re, im float64) (float64, float64) {
	r := math.Hypot(re, im)
	a := math.Sqrt((r + re) / 2)
	b := math.Sqrt((r - re) / 2)
	if im < 0 {
		b = -b
	}
	return a, b
}

// AndersonDarlingSF returns the upper tail of the Anderson-Darling limit law
// of a sum of copies independent terms (no unit). x up to 700 is valid
// (larger gives 0), copies is 1 to 1000. InvalidInputError names x or copies.
func AndersonDarlingSF[T Float](x T, copies int) (T, error) {
	if !isFinite(x) {
		return 0, invalid("x", "must be finite")
	}
	if copies <= 0 || copies > 1000 {
		return 0, invalid("copies", "must be from 1 to 1000")
	}
	xf := toF64(x)
	if xf <= 0 {
		return 1, nil
	}
	if xf > 700 {
		return 0, nil
	}
	c := 1.0 - 1.0/(2.0+math.Sqrt(xf))
	return clamp01(T(adSFAt(xf, copies, c))), nil
}

func adSFAt(x float64, copies int, c float64) float64 {
	pi := math.Pi
	half := countF64(copies) * 0.5
	// The aliasing error of the trapezoidal rule is about exp(-2 pi (1 - c) / h).
	h := math.Min(pi*(1.0-c)/20.0, 1.0/10.0)
	ln2pi := math.Log(2.0 * pi)
	total, prevPhase, env0 := 0.0, 0.0, 0.0
	for k := range 4_000_000 {
		y := float64(k) * h
		wr, wi := csqrt(1.0+8.0*c, 8.0*y)
		a, b := pi*0.5*wr, pi*0.5*wi
		sa, ca := math.Sincos(a)
		var lnCos float64
		if b < 1.0 {
			sh := math.Sinh(b)
			lnCos = 0.5 * math.Log(ca*ca+sh*sh)
		} else {
			t := math.Exp(-2.0 * b)
			lnCos = b - math.Ln2 + 0.5*math.Log1p(2.0*t*math.Cos(2.0*a)+t*t)
		}
		lnS := 0.5 * math.Log(c*c+y*y)
		lnP := lnCos - ln2pi - lnS
		// arg of -cos(a + i b) is atan2(sin a sinh b, -cos a cosh b)
		phase := math.Atan2(sa*math.Sinh(b), -ca*math.Cosh(b)) - math.Atan2(y, c)
		twoPi := 2.0 * pi
		for phase-prevPhase > pi {
			phase -= twoPi
		}
		for phase-prevPhase < -pi {
			phase += twoPi
		}
		if k == 0 {
			phase = 0.0
		}
		prevPhase = phase
		lnEnv := -c*x - half*lnP - lnS
		env := math.Exp(lnEnv)
		arg := -y*x - half*phase - math.Atan2(y, c)
		f := env * math.Cos(arg)
		if k == 0 {
			total += 0.5 * f
			env0 = env
		} else {
			total += f
			if env < env0/1e18 && y > 1.0 {
				break
			}
		}
	}
	return total * h / pi
}

// AndersonDarlingSFAt is AndersonDarlingSF with the contour position c given
// (0 < c < 1); the result does not depend on c within the accuracy of the
// method, so a test can move it. x is above 0 and at most 700.
// InvalidInputError names x, copies or c.
func AndersonDarlingSFAt[T Float](x T, copies int, c T) (T, error) {
	if !isFinite(x) || x <= 0 || toF64(x) > 700 {
		return 0, invalid("x", "must be above 0 and at most 700")
	}
	if copies <= 0 || copies > 1000 {
		return 0, invalid("copies", "must be from 1 to 1000")
	}
	if isNaN(c) || c <= 0 || c >= 1 {
		return 0, invalid("c", "must be above 0 and below 1")
	}
	return T(adSFAt(toF64(x), copies, toF64(c))), nil
}

// AndersonDarlingOneSample tests values of a model CDF against the uniform
// law on (0, 1) with the statistic A2. cdfValues is sorted in place; every
// value must be above 0 and below 1. InvalidInputError names cdf_values.
func AndersonDarlingOneSample[T Float](cdfValues []T) (TestResult[T], error) {
	n, err := checkData("cdf_values", cdfValues, 1)
	if err != nil {
		return TestResult[T]{}, err
	}
	for _, v := range cdfValues {
		if isNaN(v) || v <= 0 || v >= 1 {
			return TestResult[T]{}, invalid("cdf_values", "every value must be above 0 and below 1")
		}
	}
	slices.SortFunc(cdfValues, totalCmp[T])
	length := len(cdfValues)
	var s sum[T]
	w := T(1)
	for i, u := range cdfValues {
		mirror := cdfValues[length-1-i]
		s.add(T(w * T(ln(u)+ln(1-mirror))))
		w += 2
	}
	a2 := -n - T(s.value()/n)
	p, err := AndersonDarlingSF(a2, 1)
	if err != nil {
		return TestResult[T]{}, err
	}
	return TestResult[T]{Statistic: a2, PValue: p}, nil
}

// AndersonDarlingKSample tests whether k samples come from one distribution.
// data holds the samples one after the other, sizes their lengths (at least 2
// samples, none empty, at least 4 values). scratch needs 2 len(data) entries.
// The p-value is approximate. InvalidInputError names data, sizes or scratch.
// NoValueError means all pooled values are equal.
func AndersonDarlingKSample[T Float](data []T, sizes []int, scratch []T) (AdKSampleResult[T], error) {
	var zero AdKSampleResult[T]
	nt, err := checkData("data", data, 4)
	if err != nil {
		return zero, err
	}
	k := len(sizes)
	kf, ok := countOf[T](k)
	if !ok {
		return zero, invalid("sizes", "has too many values")
	}
	if k < 2 || slices.Contains(sizes, 0) {
		return zero, invalid("sizes", "needs at least 2 samples, each nonempty")
	}
	total, err := sizesTotal(sizes, len(data))
	if err != nil {
		return zero, err
	}
	if err := checkLen("scratch", len(scratch), 2*total); err != nil {
		return zero, err
	}
	pooled, per := scratch[:total], scratch[total:2*total]
	copy(pooled, data)
	copy(per, data)
	slices.SortFunc(pooled, totalCmp[T])
	start := 0
	for _, s := range sizes {
		slices.SortFunc(per[start:start+s], totalCmp[T])
		start += s
	}
	if pooled[0] == pooled[total-1] {
		return zero, noValue("all pooled values are equal")
	}
	acc, err := adKSum(pooled, per, sizes, nt)
	if err != nil {
		return zero, err
	}
	a2 := acc / nt
	v := adNullVariance(sizes, total, kf, nt)
	pi := math.Pi
	w := T(T(2*(kf-1)) * T(pi*pi/3.0-3.0))
	mean := kf - 1
	z := mean + T((a2-mean)*sqrt(w/v))
	p, err := AndersonDarlingSF(z, k-1)
	if err != nil {
		return zero, err
	}
	return AdKSampleResult[T]{Statistic: a2, Mean: mean, Variance: v, PValue: p}, nil
}

func sizesTotal(sizes []int, want int) (int, error) {
	total := 0
	for _, s := range sizes {
		if s < 0 || total+s < total {
			return 0, invalid("sizes", "sum overflows")
		}
		total += s
	}
	if total != want {
		return 0, invalid("sizes", "must add up to the length of data")
	}
	return total, nil
}

func adKSum[T Float](pooled, per []T, sizes []int, nt T) (T, error) {
	total := len(pooled)
	var acc sum[T]
	start := 0
	for _, s := range sizes {
		sample := per[start : start+s]
		start += s
		ni, ok := countOf[T](s)
		if !ok {
			return 0, invalid("sizes", "too large")
		}
		var inner sum[T]
		b, mi := 0, 0
		for b < total {
			z := pooled[b]
			l := 0
			for b < total && pooled[b] == z {
				b++
				l++
			}
			for mi < len(sample) && sample[mi] <= z {
				mi++
			}
			if b == total {
				break
			}
			bj, _ := countOf[T](b)
			lj, _ := countOf[T](l)
			mij, _ := countOf[T](mi)
			dev := T(nt*mij) - T(ni*bj)
			inner.add(T(T(lj*dev)*dev) / T(bj*(nt-bj)))
		}
		acc.add(inner.value() / ni)
	}
	return acc.value(), nil
}

func adNullVariance[T Float](sizes []int, total int, kf, nt T) T {
	inv := func(i int) T {
		v, ok := countOf[T](i)
		if !ok {
			return 1
		}
		return 1 / v
	}
	var hSum sum[T]
	for _, s := range sizes {
		hSum.add(inv(s))
	}
	hh := hSum.value()
	var qs sum[T]
	for i := 1; i < total; i++ {
		qs.add(inv(i))
	}
	q := qs.value()
	// g = sum_(i=1..N-2) S_i/(N-i), S_i = sum_(j=i+1..N-1) 1/j, built downward.
	var gs sum[T]
	run := T(0)
	for i := total - 2; i >= 1; i-- {
		run += inv(i + 1)
		gs.add(T(run * inv(total-i)))
	}
	g := gs.value()
	a := T(T(T(4*g)-6)*(kf-1)) + T(T(10-T(6*g))*hh)
	b := T(T(T(2*g)-4)*T(kf*kf)) + T(T(8*q)*kf) + T(T(T(2*g)-T(14*q)-4)*hh) - T(8*q) + T(4*g) - 6
	c := T(T(T(6*q)+T(2*g)-2)*T(kf*kf)) + T(T(T(4*q)-T(4*g)+6)*kf) + T(T(T(2*q)-6)*hh) + T(4*q)
	d := T(T(T(2*q)+6)*T(kf*kf)) - T(T(4*q)*kf)
	num := T(T(a*T(T(nt*nt)*nt)) + T(b*T(nt*nt)) + T(c*nt) + d)
	return num / T(T((nt-1)*(nt-2))*(nt-3))
}
