package stats

import (
	"math"
	"math/big"
)

// CategoricalTest is the result of a chi-square or G test. The values have no unit.
type CategoricalTest[T Float] struct {
	Statistic   T // Statistic is the chi-square or G statistic.
	DF          T // DF is the number of degrees of freedom.
	PValue      T // PValue is the upper-tail p-value in [0,1].
	MinExpected T // MinExpected is the smallest expected count; under 5 warns of a weak approximation.
}

func ratioOK(a, b float64) bool {
	return math.Abs(a-b) <= 1e-8*math.Max(math.Abs(a), math.Abs(b))
}

// chiSquareSF is the upper tail of the chi-square distribution with df degrees of freedom.
func chiSquareSF[T Float](x, df T) T {
	if isNaN(x) || x <= 0 {
		return 1
	}
	if !isFinite(x) {
		return 0
	}
	a := df * 0.5
	x *= 0.5
	if df == 1 {
		return erfc(sqrt(x))
	}
	front := exp(T(a*ln(x)) - x - lnGamma(a))
	if x < a+1 {
		term := 1 / a
		total := term
		n := a
		for range 200000 {
			n++
			term = T(term * x / n)
			total += term
			if term <= T(total*epsilon[T]()*0.5) {
				break
			}
		}
		return fmax(1-T(front*total), 0)
	}
	terms := 32
	prev := T(math.NaN())
	for {
		t := x + T(2*terms+1) - a
		for n := terms; n >= 1; n-- {
			nf := T(n)
			b := x + T(2*n-1) - a
			t = b - T(nf*(nf-a))/t
		}
		cur := front / t
		settled := abs(cur-prev) <= T(4*epsilon[T]()*abs(cur))
		prev = cur
		if settled || terms >= 1<<20 {
			break
		}
		terms *= 2
	}
	return fmin(prev, 1)
}

func ln1p[T Float](x T) T {
	u := 1 + x
	switch {
	case u == 1:
		return x
	case u <= 0:
		return T(math.NaN())
	}
	return T(ln(u) * x / (u - 1))
}

// ln1pMinusX is ln(1+x)-x, by its series for a small x (no cancellation).
func ln1pMinusX[T Float](x T) T {
	if abs(x) >= 0.25 {
		return ln1p(x) - x
	}
	power := T(x * x)
	var s sum[T]
	sign := T(-1)
	for k := 2; k < 200; k++ {
		term := T(sign * power / T(k))
		s.add(term)
		if abs(term) <= T(epsilon[T]()*0.01*abs(x)*abs(x)) {
			break
		}
		power = T(power * x)
		sign = -sign
	}
	return s.value()
}

// gTerm is O ln(O/E) - (O-E) from dd = O-E.
func gTerm[T Float](o, e, dd T) T {
	if o == 0 {
		return e
	}
	return T(o*ln1pMinusX(dd/e)) + T(dd*dd/e)
}

func floatOf[T Float](n uint64) (T, error) {
	if n > math.MaxInt64 {
		return 0, invalid("table", "count is too large for this type")
	}
	v, ok := countOf[T](int(n))
	if !ok {
		return 0, invalid("table", "count is too large for this type")
	}
	return v, nil
}

func bigOf(n uint64) *big.Int { return new(big.Int).SetUint64(n) }

func bigToT[T Float](v *big.Int) T {
	f, _ := new(big.Float).SetInt(v).Float64()
	return fromF64[T](f)
}

// checkTable checks the table and returns its total.
func checkTable[T Float](table []uint64, rows, cols int) (uint64, error) {
	if rows <= 0 || cols <= 0 || rows > len(table) || len(table) != rows*cols {
		return 0, invalid("table", "length must be rows * cols, both above 0")
	}
	var n uint64
	for _, v := range table {
		if v > math.MaxUint64-n {
			return 0, invalid("table", "total overflows")
		}
		n += v
	}
	if _, err := floatOf[T](n); err != nil {
		return 0, err
	}
	if n == 0 {
		return 0, invalid("table", "total is 0")
	}
	for i := range rows {
		zero := true
		for _, v := range table[i*cols : (i+1)*cols] {
			zero = zero && v == 0
		}
		if zero {
			return 0, invalid("table", "a row sum is 0")
		}
	}
	for j := range cols {
		zero := true
		for i := range rows {
			zero = zero && table[i*cols+j] == 0
		}
		if zero {
			return 0, invalid("table", "a column sum is 0")
		}
	}
	return n, nil
}

// eachCell calls f(O, E, d, N) per cell; d = O*N - r*c is exact, so O-E = d/N.
func eachCell[T Float](table []uint64, rows, cols int, n uint64, f func(o, e, d, nt T)) {
	nb := bigOf(n)
	nt := bigToT[T](nb)
	colSums := make([]*big.Int, cols)
	for j := range cols {
		colSums[j] = new(big.Int)
		for i := range rows {
			colSums[j].Add(colSums[j], bigOf(table[i*cols+j]))
		}
	}
	for i := range rows {
		r := new(big.Int)
		for _, v := range table[i*cols : (i+1)*cols] {
			r.Add(r, bigOf(v))
		}
		for j := range cols {
			o := bigOf(table[i*cols+j])
			rc := new(big.Int).Mul(r, colSums[j])
			d := new(big.Int).Sub(new(big.Int).Mul(o, nb), rc)
			f(bigToT[T](o), bigToT[T](rc)/nt, bigToT[T](d), nt)
		}
	}
}

func independenceDF[T Float](rows, cols int) (T, error) {
	if rows < 2 {
		return 0, invalid("rows", "must be at least 2")
	}
	if cols < 2 {
		return 0, invalid("cols", "must be at least 2")
	}
	v, ok := countOf[T]((rows - 1) * (cols - 1))
	if !ok {
		return 0, invalid("table", "too many cells")
	}
	return v, nil
}

func minExpected[T Float](table []uint64, rows, cols int, n uint64) T {
	m := T(math.Inf(1))
	eachCell(table, rows, cols, n, func(_, e, _, _ T) { m = fmin(m, e) })
	return m
}

// ChiSquareIndependence tests whether rows and columns of a table of counts are independent.
// The table is row-major. E=(row)(column)/N, chi2=sum (O-E)^2/E, df=(r-1)(c-1); with yates
// (2 x 2 only) each term is max(0,|O-E|-1/2)^2/E. The statistic has no unit.
// InvalidInputError names table (wrong length, total 0 or too large, a zero row or column
// sum), rows or cols (under 2), or yates (table not 2 x 2).
func ChiSquareIndependence[T Float](table []uint64, rows, cols int, yates bool) (CategoricalTest[T], error) {
	n, err := checkTable[T](table, rows, cols)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	df, err := independenceDF[T](rows, cols)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	if yates && (rows != 2 || cols != 2) {
		return CategoricalTest[T]{}, invalid("yates", "needs a 2 x 2 table")
	}
	var s sum[T]
	eachCell(table, rows, cols, n, func(_, e, d, nt T) {
		q := abs(d / nt)
		if yates {
			q = fmax(q-0.5, 0)
		}
		s.add(T(q*q) / e)
	})
	stat := s.value()
	return CategoricalTest[T]{stat, df, chiSquareSF(stat, df), minExpected[T](table, rows, cols, n)}, nil
}

// ExpectedCounts returns the counts that a table would hold under independence, row-major.
// It returns the errors of ChiSquareIndependence for the table.
func ExpectedCounts[T Float](table []uint64, rows, cols int) ([]T, error) {
	n, err := checkTable[T](table, rows, cols)
	if err != nil {
		return nil, err
	}
	out := make([]T, 0, len(table))
	eachCell(table, rows, cols, n, func(_, e, _, _ T) { out = append(out, e) })
	return out, nil
}

func checkGof[T Float](observed []uint64, expected []T, params int) (df, minE T, err error) {
	if len(observed) == 0 || len(observed) != len(expected) {
		return 0, 0, invalid("expected", "must have the length of observed, above 0")
	}
	k := len(observed)
	if params < 0 || params >= k || k-1-params < 1 {
		return 0, 0, invalid("estimated_parameters", "leaves fewer than 1 degree of freedom")
	}
	df, ok := countOf[T](k - 1 - params)
	if !ok {
		return 0, 0, invalid("observed", "too long")
	}
	var so, se float64
	minE = T(math.Inf(1))
	for i, o := range observed {
		e := expected[i]
		if isNaN(e) || e <= 0 || !isFinite(e) {
			return 0, 0, invalid("expected", "every value must be finite and above 0")
		}
		if _, err = floatOf[T](o); err != nil {
			return 0, 0, err
		}
		so += float64(o)
		se += toF64(e)
		minE = fmin(minE, e)
	}
	if !ratioOK(so, se) {
		return 0, 0, invalid("expected", "must have the sum of observed within 1e-8")
	}
	return df, minE, nil
}

// ChiSquareGof tests whether counts in classes match expected counts. df=k-1-estimatedParameters.
// InvalidInputError names expected (not above 0, not finite, a length that differs, or a sum
// that differs from the sum of observed by more than 1e-8 relative) or estimated_parameters
// (df under 1).
func ChiSquareGof[T Float](observed []uint64, expected []T, estimatedParameters int) (CategoricalTest[T], error) {
	df, minE, err := checkGof(observed, expected, estimatedParameters)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	var s sum[T]
	for i, o := range observed {
		ot, _ := floatOf[T](o)
		d := ot - expected[i]
		s.add(T(d*d) / expected[i])
	}
	stat := s.value()
	return CategoricalTest[T]{stat, df, chiSquareSF(stat, df), minE}, nil
}

// ChiSquareGofUniform tests whether counts in classes are equal.
// InvalidInputError names observed for fewer than 2 classes or a total of 0.
func ChiSquareGofUniform[T Float](observed []uint64) (CategoricalTest[T], error) {
	if len(observed) < 2 {
		return CategoricalTest[T]{}, invalid("observed", "needs at least 2 classes")
	}
	var n uint64
	for _, o := range observed {
		if o > math.MaxUint64-n {
			return CategoricalTest[T]{}, invalid("observed", "total overflows")
		}
		n += o
	}
	nt, err := floatOf[T](n)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	if n == 0 {
		return CategoricalTest[T]{}, invalid("observed", "total is 0")
	}
	k, ok := countOf[T](len(observed))
	if !ok {
		return CategoricalTest[T]{}, invalid("observed", "too long")
	}
	e := nt / k
	var s sum[T]
	for _, o := range observed {
		ot, _ := floatOf[T](o)
		d := ot - e
		s.add(T(d*d) / e)
	}
	df, _ := countOf[T](len(observed) - 1)
	stat := s.value()
	return CategoricalTest[T]{stat, df, chiSquareSF(stat, df), e}, nil
}

// GTestGof tests counts in classes against expected counts with the likelihood-ratio
// statistic G. A cell with O=0 adds E. It returns the errors of ChiSquareGof.
func GTestGof[T Float](observed []uint64, expected []T, estimatedParameters int) (CategoricalTest[T], error) {
	df, minE, err := checkGof(observed, expected, estimatedParameters)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	var s sum[T]
	for i, o := range observed {
		ot, _ := floatOf[T](o)
		// The sum of (O-E) is added back: it is 0 when the sums agree exactly.
		s.add(gTerm(ot, expected[i], ot-expected[i]) + (ot - expected[i]))
	}
	stat := 2 * s.value()
	return CategoricalTest[T]{stat, df, chiSquareSF(stat, df), minE}, nil
}

// GTestIndependence tests independence in a table of counts with the likelihood-ratio
// statistic G. It returns the errors of ChiSquareIndependence without yates.
func GTestIndependence[T Float](table []uint64, rows, cols int) (CategoricalTest[T], error) {
	n, err := checkTable[T](table, rows, cols)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	df, err := independenceDF[T](rows, cols)
	if err != nil {
		return CategoricalTest[T]{}, err
	}
	var s sum[T]
	eachCell(table, rows, cols, n, func(o, e, d, nt T) { s.add(gTerm(o, e, d/nt)) })
	stat := 2 * s.value()
	return CategoricalTest[T]{stat, df, chiSquareSF(stat, df), minExpected[T](table, rows, cols, n)}, nil
}

// CramersV measures the strength of association in a table of counts, from 0 to 1.
// It returns the errors of ChiSquareIndependence without yates.
func CramersV[T Float](table []uint64, rows, cols int) (T, error) {
	r, err := ChiSquareIndependence[T](table, rows, cols, false)
	if err != nil {
		return 0, err
	}
	var total uint64
	for _, v := range table {
		total += v
	}
	n, err := floatOf[T](total)
	if err != nil {
		return 0, err
	}
	m, ok := countOf[T](min(rows, cols) - 1)
	if !ok {
		return 0, invalid("table", "too large")
	}
	return fmin(sqrt(r.Statistic/T(n*m)), 1), nil
}

// PhiCoefficient measures the association of two yes/no variables, from -1 to 1:
// (ad-bc)/sqrt((a+b)(c+d)(a+c)(b+d)). NoValueError when a margin is 0;
// InvalidInputError names table when a count is too large.
func PhiCoefficient[T Float](a, b, c, d uint64) (T, error) {
	ab, bb, cb, db := bigOf(a), bigOf(b), bigOf(c), bigOf(d)
	add := func(x, y *big.Int) *big.Int { return new(big.Int).Add(x, y) }
	margins := [4]*big.Int{add(ab, bb), add(cb, db), add(ab, cb), add(bb, db)}
	for _, m := range margins {
		if m.Sign() == 0 {
			return 0, noValue("a margin of the table is 0")
		}
	}
	top := new(big.Int).Sub(new(big.Int).Mul(ab, db), new(big.Int).Mul(bb, cb))
	if !top.IsInt64() {
		return 0, invalid("table", "too large")
	}
	den := sqrt(bigToT[T](new(big.Int).Mul(margins[0], margins[1]))) * sqrt(bigToT[T](new(big.Int).Mul(margins[2], margins[3])))
	return fmin(fmax(bigToT[T](top)/den, -1), 1), nil
}

// binomialHalfCDFExact is sum_{k<=m} C(n,k)/2^n for n <= 1000 with exact integers.
func binomialHalfCDFExact[T Float](n, m uint64) T {
	term := big.NewInt(1)
	total := big.NewInt(1)
	for k := uint64(0); k < m; k++ {
		term.Mul(term, bigOf(n-k))
		term.Div(term, bigOf(k+1))
		total.Add(total, term)
	}
	f, _ := new(big.Float).SetInt(total).Float64()
	return fromF64[T](math.Ldexp(f, -int(n&0x3ff)))
}

// McNemar tests paired yes/no data. Not exact: statistic (b-c)^2/(b+c), 1 df, chi-square
// tail. Exact: statistic min(b,c) and p=min(1, 2 P(X<=min(b,c))) with X~Binomial(b+c,1/2).
// InvalidInputError names b when b+c is 0, overflows or is too large for the type.
func McNemar[T Float](b, c uint64, exact bool) (TestResult[T], error) {
	if b > math.MaxUint64-c {
		return TestResult[T]{}, invalid("b", "b + c overflows")
	}
	n := b + c
	if n == 0 {
		return TestResult[T]{}, invalid("b", "b + c must be above 0")
	}
	nt, err := floatOf[T](n)
	if err != nil {
		return TestResult[T]{}, err
	}
	m := min(b, c)
	mt, _ := floatOf[T](m)
	if !exact {
		hi, _ := floatOf[T](max(b, c))
		d := hi - mt
		stat := T(d*d) / nt
		return TestResult[T]{stat, chiSquareSF(stat, 1)}, nil
	}
	var tail T
	switch {
	case n <= 1000:
		tail = binomialHalfCDFExact[T](n, m)
	case 2*m >= n:
		tail = 1
	default:
		tail = incBeta(nt-mt, mt+1, 0.5, 0.5)
	}
	return TestResult[T]{mt, fmin(2*tail, 1)}, nil
}
