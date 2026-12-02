package stats

// Mean returns m0 + sum(x-m0)/n, where m0=sum(x)/n, in the data unit.
// InvalidInputError identifies nonfinite, empty, or inexact-length data;
// NoValueError indicates a nonfinite result. Data is unchanged.
func Mean[T Float](data []T) (T, error) {
	n, err := checkData("data", data, 1)
	if err != nil {
		return 0, err
	}
	return finiteValue(momentCenter(data, n))
}

func momentCenter[T Float](data []T, n T) T {
	var s, correction sum[T]
	for _, x := range data {
		s.add(x)
	}
	m0 := s.value() / n
	for _, x := range data {
		correction.add(x - m0)
	}
	return m0 + correction.value()/n
}

func constantData[T Float](data []T) bool {
	if len(data) == 0 {
		return false
	}
	for _, x := range data {
		if x != data[0] {
			return false
		}
	}
	return true
}

// Variance returns (sum(d²)-sum(d)²/n)/D, where d=x-Mean(data) and
// D is n (biased) or n-1 (corrected), in squared data units.
// InvalidInputError identifies invalid data (minimum length 1, corrected 2);
// NoValueError indicates a nonfinite result. Constant data gives zero.
func Variance[T Float](data []T, bias Bias) (T, error) {
	minimum := 1
	if bias == BiasCorrected {
		minimum = 2
	}
	n, err := checkData("data", data, minimum)
	if err != nil {
		return 0, err
	}
	if constantData(data) {
		return finiteValue(T(0))
	}
	m := momentCenter(data, n)
	var squares, residual sum[T]
	for _, x := range data {
		d := x - m
		squares.add(d * d)
		residual.add(d)
	}
	r := residual.value()
	denominator := n
	if bias == BiasCorrected {
		denominator = n - 1
	}
	return finiteValue((squares.value() - T(r*(r/n))) / denominator)
}

func scaledMoments[T Float](data []T, n T) (T, T, T, error) {
	if constantData(data) {
		return 0, 0, 0, noValue("zero variance")
	}
	m := momentCenter(data, n)
	var scale T
	for _, x := range data {
		scale = fmax(scale, abs(x-m))
	}
	var second, third, fourth sum[T]
	for _, x := range data {
		u := (x - m) / scale
		square := u * u
		second.add(square)
		third.add(square * u)
		fourth.add(square * square)
	}
	return second.value() / n, third.value() / n, fourth.value() / n, nil
}

// Skewness returns unitless g1=m3/m2^(3/2), corrected by sqrt(n*(n-1))/(n-2).
// InvalidInputError names invalid data; NoValueError means zero spread or nonfinite output.
func Skewness[T Float](data []T, bias Bias) (T, error) {
	return momentRatio(data, bias, 3)
}

// Kurtosis returns unitless excess g2=(m4/m2)/m2-3; corrected:
// ((n+1)*g2+6)*(n-1)/((n-2)*(n-3)). Errors follow Skewness.
func Kurtosis[T Float](data []T, bias Bias) (T, error) {
	return momentRatio(data, bias, 4)
}

func momentRatio[T Float](data []T, bias Bias, degree int) (T, error) {
	minimum := 1
	if bias == BiasCorrected {
		minimum = degree
	}
	n, err := checkData("data", data, minimum)
	if err != nil {
		return 0, err
	}
	m2, m3, m4, err := scaledMoments(data, n)
	if err != nil {
		return 0, err
	}
	if degree == 3 {
		g1 := m3 / (m2 * sqrt(m2))
		if bias == BiasCorrected {
			g1 = g1 * sqrt(n*(n-1)) / (n - 2)
		}
		return finiteValue(g1)
	}
	g2 := (m4/m2)/m2 - 3
	if bias == BiasCorrected {
		g2 = (T((n+1)*g2) + 6) * (n - 1) / ((n - 2) * (n - 3))
	}
	return finiteValue(g2)
}

func weightSum[T Float](data, weights []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if len(weights) != len(data) {
		return 0, invalid("weights", "must have the same length as data")
	}
	var s sum[T]
	for _, w := range weights {
		if !isFinite(w) || w < 0 {
			return 0, invalid("weights", "must be finite and nonnegative")
		}
		s.add(w)
	}
	total := s.value()
	if total <= 0 {
		return 0, invalid("weights", "must have a positive sum")
	}
	return total, nil
}

func weightedCenter[T Float](data, weights []T, total T) T {
	var s, correction sum[T]
	for i, x := range data {
		s.add(weights[i] * x)
	}
	m0 := s.value() / total
	for i, x := range data {
		correction.add(weights[i] * (x - m0))
	}
	return m0 + correction.value()/total
}

// WeightedMean returns corrected sum(w*x)/W in data units, W=sum(w).
// InvalidInputError checks data then weights (equal length, finite, nonnegative,
// positive sum); NoValueError means nonfinite output. Zero weights are valid.
func WeightedMean[T Float](data, weights []T) (T, error) {
	return weightedMoment(data, weights, 0)
}

// WeightedVariance returns sum(w*(x-mean)²)/W in squared data units.
// Errors and weight requirements follow WeightedMean.
func WeightedVariance[T Float](data, weights []T) (T, error) {
	return weightedMoment(data, weights, 1)
}

// WeightedVarianceFrequency returns sum(w*(x-mean)²)/(W-1) in squared data units.
// Errors follow WeightedMean; NoValueError also means W<=1 or nonfinite denominator.
func WeightedVarianceFrequency[T Float](data, weights []T) (T, error) {
	return weightedMoment(data, weights, 2)
}

// WeightedVarianceReliability returns sum(w*(x-mean)²)/(W-sum(w²)/W)
// in squared data units. Errors follow WeightedMean; NoValueError also means
// a nonpositive or nonfinite denominator. Inputs are unchanged.
func WeightedVarianceReliability[T Float](data, weights []T) (T, error) {
	return weightedMoment(data, weights, 3)
}

func weightedMoment[T Float](data, weights []T, kind int) (T, error) {
	total, err := weightSum(data, weights)
	if err != nil {
		return 0, err
	}
	if kind == 0 {
		return finiteValue(weightedCenter(data, weights, total))
	}
	denominator := total
	if kind == 2 {
		denominator--
	}
	if kind == 3 {
		var squares sum[T]
		for _, w := range weights {
			squares.add(w * w)
		}
		denominator -= squares.value() / total
	}
	if kind >= 2 && (denominator <= 0 || !isFinite(denominator)) {
		return 0, noValue("the corrected weight denominator must be positive and finite")
	}
	if constantData(data) {
		return finiteValue(T(0))
	}
	m := weightedCenter(data, weights, total)
	var s sum[T]
	for i, x := range data {
		d := x - m
		s.add(T(weights[i]*d) * d)
	}
	return finiteValue(s.value() / denominator)
}
