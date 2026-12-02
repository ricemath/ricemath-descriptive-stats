package stats

import "slices"

// Mean returns m0 + sum(x-m0)/n, where m0=sum(x)/n, in the data unit.
// InvalidInputError names invalid data; NoValueError means a nonfinite result.
func Mean[T Float](data []T) (T, error) {
	n, err := checkData("data", data, 1)
	if err != nil {
		return 0, err
	}
	return finiteValue(weightedCenter(data, nil, n))
}

func constantData[T Float](data []T) bool {
	return len(data) > 0 && slices.IndexFunc(data, func(x T) bool { return x != data[0] }) < 0
}

// Variance returns (sum(d²)-sum(d)²/n)/D in squared data units, d=x-mean;
// D=n (biased) or n-1 (corrected). Errors follow Mean; corrected needs n>=2.
func Variance[T Float](data []T, bias Bias) (T, error) {
	return centralMoment(data, bias, 2)
}

// Skewness returns unitless g1=m3/m2^(3/2), corrected by sqrt(n*(n-1))/(n-2).
// Data must be finite and nonempty; corrected skewness requires at least three values.
// InvalidInputError names invalid data; NoValueError means zero spread or nonfinite output.
func Skewness[T Float](data []T, bias Bias) (T, error) {
	return centralMoment(data, bias, 3)
}

// Kurtosis returns unitless excess g2=(m4/m2)/m2-3; corrected:
// ((n+1)*g2+6)*(n-1)/((n-2)*(n-3)). Data must be finite and nonempty;
// corrected kurtosis requires at least four values. InvalidInputError names data;
// NoValueError means zero spread or nonfinite output.
func Kurtosis[T Float](data []T, bias Bias) (T, error) {
	return centralMoment(data, bias, 4)
}

func centralMoment[T Float](data []T, bias Bias, degree int) (T, error) {
	minimum := 1
	if bias == BiasCorrected {
		minimum = degree
	}
	n, err := checkData("data", data, minimum)
	if err != nil {
		return 0, err
	}
	if constantData(data) {
		if degree == 2 {
			return finiteValue(T(0))
		}
		return 0, noValue("zero variance")
	}
	if degree == 2 {
		return momentVariance(data, n, bias)
	}
	m := weightedCenter(data, nil, n)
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
	m2, m3, m4 := second.value()/n, third.value()/n, fourth.value()/n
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

func momentVariance[T Float](data []T, n T, bias Bias) (T, error) {
	m := weightedCenter(data, nil, n)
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
		if weights != nil {
			x *= weights[i]
		}
		s.add(x)
	}
	m0 := s.value() / total
	for i, x := range data {
		d := x - m0
		if weights != nil {
			d *= weights[i]
		}
		correction.add(d)
	}
	return m0 + correction.value()/total
}

// WeightedMean returns corrected sum(w*x)/W in data units, W=sum(w).
// InvalidInputError checks data then weights (equal length, finite, nonnegative,
// positive sum); NoValueError means nonfinite output.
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

// WeightedVarianceReliability returns sum(w*(x-mean)²)/(W-sum(w²)/W) in squared
// data units. Errors follow WeightedMean; NoValueError also means invalid denominator.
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
