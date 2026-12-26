package stats

import "math"

func acPrepare[T Float](data []T, maxLag, outLen int) (m, n float64, err error) {
	nt, err := checkData("data", data, 1)
	if err != nil {
		return 0, 0, err
	}
	if maxLag < 0 || maxLag >= len(data) {
		return 0, 0, invalid("max_lag", "must be below the length of data")
	}
	if err := checkLen("out", outLen, maxLag+1); err != nil {
		return 0, 0, err
	}
	lo, hi, total := math.Inf(1), math.Inf(-1), 0.0
	for _, v := range data {
		lo, hi = math.Min(lo, float64(v)), math.Max(hi, float64(v))
	}
	if hi <= lo {
		return 0, 0, noValue("the data are constant")
	}
	n = float64(nt)
	for _, v := range data {
		total += float64(v)
	}
	m0 := total / n
	dev := 0.0
	for _, v := range data {
		dev += float64(v) - m0
	}
	return m0 + dev/n, n, nil
}

func lagSum[T Float](data []T, m float64, k int) float64 {
	total := 0.0
	for i := 0; i+k < len(data); i++ {
		total += (float64(data[i]) - m) * (float64(data[i+k]) - m)
	}
	return total
}

func acDivisor(length, k int, biased bool, n float64) float64 {
	if biased {
		return n
	}
	return histNum(length - k)
}

func covariances[T Float](data []T, maxLag int, out []T, biased, scale bool) error {
	m, n, err := acPrepare(data, maxLag, len(out))
	if err != nil {
		return err
	}
	c0 := lagSum(data, m, 0) / acDivisor(len(data), 0, biased, n)
	if scale && c0 <= 0 {
		return noValue("the variance is 0")
	}
	for k := 0; k <= maxLag; k++ {
		c := lagSum(data, m, k) / acDivisor(len(data), k, biased, n)
		if scale {
			c /= c0
		}
		if out[k], err = finiteValue(T(c)); err != nil {
			return err
		}
	}
	return nil
}

// AutocovarianceBiased writes the autocovariance for lags 0 to maxLag (divisor
// n) into out (at least maxLag+1 values), in squared data units.
// InvalidInputError names "data", "max_lag" or "out"; NoValueError means
// constant data.
func AutocovarianceBiased[T Float](data []T, maxLag int, out []T) error {
	return covariances(data, maxLag, out, true, false)
}

// AutocovarianceUnbiased is AutocovarianceBiased with the divisor n - k.
func AutocovarianceUnbiased[T Float](data []T, maxLag int, out []T) error {
	return covariances(data, maxLag, out, false, false)
}

// AutocorrelationBiased writes r_k = c_k / c_0 (divisor n), no unit.
func AutocorrelationBiased[T Float](data []T, maxLag int, out []T) error {
	return covariances(data, maxLag, out, true, true)
}

// AutocorrelationUnbiased writes r_k = c_k / c_0 (divisor n - k), no unit.
func AutocorrelationUnbiased[T Float](data []T, maxLag int, out []T) error {
	return covariances(data, maxLag, out, false, true)
}

// LjungBox returns Q = n (n + 2) sum_(k=1..h) r_k^2 / (n - k) with the biased
// r_k, for h = maxLag (at least 1). There is no p-value.
func LjungBox[T Float](data []T, maxLag int) (T, error) {
	if maxLag == 0 {
		if _, err := checkData("data", data, 1); err != nil {
			return 0, err
		}
		return 0, invalid("max_lag", "must be at least 1")
	}
	m, n, err := acPrepare(data, maxLag, maxLag+1)
	if err != nil {
		return 0, err
	}
	c0 := lagSum(data, m, 0)
	if c0 <= 0 {
		return 0, noValue("the variance is 0")
	}
	q := 0.0
	for k := 1; k <= maxLag; k++ {
		r := lagSum(data, m, k) / c0
		q += r * r / (n - histNum(k))
	}
	return finiteValue(T(n * (n + 2) * q))
}
