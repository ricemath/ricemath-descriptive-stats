package stats

import "slices"

// Quantile sorts data in place and returns the Hyndman-Fan quantile of kind at p:
// h=n*p+m, j=floor(h), g=h-j, Q=(1-gamma)*x(j)+gamma*x(j+1), indices clamped to
// [1,n]; unit of data. InvalidInputError names "data" (empty, nonfinite), then "p"
// (finite, 0 to 1).
func Quantile[T Float](data []T, p T, kind QuantileType) (T, error) {
	return quantileOf(data, p, kind, false)
}

// QuantileSorted is Quantile for ascending data, which it does not change.
// InvalidInputError names "data" (invalid or not sorted), then "p".
func QuantileSorted[T Float](sorted []T, p T, kind QuantileType) (T, error) {
	return quantileOf(sorted, p, kind, true)
}

func quantileOf[T Float](data []T, p T, kind QuantileType, sorted bool) (T, error) {
	n, err := checkData("data", data, 1)
	if sorted && err == nil {
		err = checkSorted("data", data)
	}
	if err == nil {
		err = checkProbability("p", p)
	}
	if err == nil && !sorted {
		err = SortValues(data)
	}
	if err != nil {
		return 0, err
	}
	j, gamma := position(n, p, kind)
	idx := int(min(max(j, 0), n)) // x(0)=x(1) and x(n+1)=x(n)
	return interpolate(data[max(idx-1, 0)], data[min(idx, len(data)-1)], gamma), nil
}

// Iqr sorts data in place and returns Q(3/4)-Q(1/4) of kind, in data units.
// InvalidInputError names "data"; NoValueError means a nonfinite difference.
func Iqr[T Float](data []T, kind QuantileType) (T, error) {
	upper, err := Quantile(data, 0.75, kind)
	if err != nil {
		return 0, err
	}
	lower, err := QuantileSorted(data, 0.25, kind)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(upper - lower))
}

// position returns j=floor(h) and gamma for the type.
func position[T Float](n, p T, kind QuantileType) (j, gamma T) {
	if kind <= QuantileTypeType3 {
		j0, hi, lo := floorProduct(n, p)
		whole := hi == 0 && lo == 0
		if kind <= QuantileTypeType2 {
			if !whole {
				return j0, 1
			}
			return j0, T(kind-QuantileTypeType1) * 0.5
		}
		j = j0 - 1
		if hi > 0.5 || (hi == 0.5 && lo >= 0) {
			j = j0
		}
		if hi == 0.5 && lo == 0 && floor(j*0.5) == j*0.5 {
			return j, 0
		}
		return j, 1
	}
	third := T(1) / T(3)
	h := [...]T{
		QuantileTypeType4: T(n * p),
		QuantileTypeType5: T(n*p) + 0.5,
		QuantileTypeType6: T((n + 1) * p),
		QuantileTypeType7: T((n-1)*p) + 1,
		QuantileTypeType8: T(T(n+third)*p) + third,
		QuantileTypeType9: T(T(n+0.25)*p) + 0.375,
	}[min(kind, QuantileTypeType9)]
	j = floor(h)
	return j, h - j
}

func interpolate[T Float](a, b, gamma T) T {
	switch gamma {
	case 0:
		return a
	case 1:
		return b
	}
	if step := T(b - a); isFinite(step) {
		return a + T(gamma*step)
	}
	return T(T(1-gamma)*a) + T(gamma*b)
}

// WeightedQuantile sorts data and weights together (by data) and returns the
// first x whose cumulative weight reaches p*W, W=sum(weights); unit of data.
// InvalidInputError names "data", then "weights" (same length, finite, nonnegative,
// positive finite sum), then "p".
func WeightedQuantile[T Float](data []T, weights []T, p T) (T, error) {
	return weightedOf(data, weights, p, false)
}

// WeightedQuantileSorted is WeightedQuantile for ascending data, left unchanged.
// InvalidInputError names "data" (invalid or not sorted), "weights", then "p".
func WeightedQuantileSorted[T Float](sorted []T, weights []T, p T) (T, error) {
	return weightedOf(sorted, weights, p, true)
}

// WeightedMedian is WeightedQuantile at p=1/2; same errors.
func WeightedMedian[T Float](data []T, weights []T) (T, error) {
	return WeightedQuantile(data, weights, 0.5)
}

func weightedOf[T Float](data, weights []T, p T, sorted bool) (T, error) {
	_, err := checkData("data", data, 1)
	if sorted && err == nil {
		err = checkSorted("data", data)
	}
	var total T
	if err == nil {
		total, err = checkWeights(data, weights)
	}
	if err == nil {
		err = checkProbability("p", p)
	}
	if err != nil {
		return 0, err
	}
	if !sorted {
		sortPairs(data, weights)
	}
	hi := T(p * total)
	lo := mulAdd(p, total, -hi)
	var cumulative sum[T]
	last := T(0)
	for i, x := range data {
		cumulative.add(weights[i])
		if c := cumulative.value(); weights[i] > 0 {
			if last = x; c > hi || (c == hi && lo <= 0) {
				return x, nil
			}
		}
	}
	return last, nil
}

func checkWeights[T Float](data, weights []T) (T, error) {
	const msg = "must match data and be finite and nonnegative"
	if len(weights) != len(data) {
		return 0, invalid("weights", msg)
	}
	var s sum[T]
	for _, w := range weights {
		if !isFinite(w) || w < 0 {
			return 0, invalid("weights", msg)
		}
		s.add(w)
	}
	if total := s.value(); isFinite(total) && total > 0 {
		return total, nil
	}
	return 0, invalid("weights", "sum must be positive and finite")
}

// sortPairs orders data ascending (total order) and moves the weights with it.
func sortPairs[T Float](data, weights []T) {
	idx := make([]int, len(data))
	for i := range idx {
		idx[i] = i
	}
	slices.SortStableFunc(idx, func(a, b int) int { return totalCmp(data[a], data[b]) })
	x, w := slices.Clone(data), slices.Clone(weights)
	for i, k := range idx {
		data[i], weights[i] = x[k], w[k]
	}
}
