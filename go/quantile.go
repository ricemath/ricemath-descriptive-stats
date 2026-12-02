package stats

// Quantile sorts data in place and returns the sample quantile of kind at p
// (Hyndman-Fan types 1 to 9): h=n*p+m, j=floor(h), g=h-j and
// Q=(1-gamma)*x(j)+gamma*x(j+1), indices clamped to [1,n]. The unit is the data
// unit. InvalidInputError names "data" (empty, nonfinite, inexact length), then "p"
// (finite, from 0 to 1).
func Quantile[T Float](data []T, p T, kind QuantileType) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if err := checkProbability("p", p); err != nil {
		return 0, err
	}
	if err := SortValues(data); err != nil {
		return 0, err
	}
	return QuantileSorted(data, p, kind)
}

// QuantileSorted is Quantile for data that is already ascending; data is not
// changed. InvalidInputError names "data" (invalid or not sorted), then "p".
func QuantileSorted[T Float](sorted []T, p T, kind QuantileType) (T, error) {
	n, err := checkData("data", sorted, 1)
	if err != nil {
		return 0, err
	}
	if err := checkSorted("data", sorted); err != nil {
		return 0, err
	}
	if err := checkProbability("p", p); err != nil {
		return 0, err
	}
	j, gamma := position(n, p, kind)
	// x(0)=x(1) and x(n+1)=x(n): clamp j to [0,n].
	idx := 0
	switch {
	case j >= n:
		idx = len(sorted)
	case j > 0:
		idx = int(j)
	}
	lower := sorted[max(idx-1, 0)]
	upper := sorted[min(idx, len(sorted)-1)]
	return interpolate(lower, upper, gamma), nil
}

// Iqr sorts data in place and returns Q(3/4)-Q(1/4) of kind, in data units.
// InvalidInputError names "data"; NoValueError means a nonfinite difference.
func Iqr[T Float](data []T, kind QuantileType) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if err := SortValues(data); err != nil {
		return 0, err
	}
	const quarter = 0.25
	upper, err := QuantileSorted(data, 1-quarter, kind)
	if err != nil {
		return 0, err
	}
	lower, err := QuantileSorted(data, quarter, kind)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(upper - lower))
}

// position returns j=floor(h) and gamma for the type.
func position[T Float](n, p T, kind QuantileType) (j, gamma T) {
	var h T
	switch kind {
	case QuantileTypeType4:
		h = T(n * p)
	case QuantileTypeType5:
		h = T(n*p) + 0.5
	case QuantileTypeType6:
		h = T((n + 1) * p)
	case QuantileTypeType7:
		h = T((n-1)*p) + 1
	case QuantileTypeType8:
		third := T(1) / T(3)
		h = T(T(n+third)*p) + third
	case QuantileTypeType9:
		h = T(T(n+0.25)*p) + 0.375
	default:
		return jumpPosition(n, p, kind)
	}
	j = floor(h)
	return j, h - j
}

// jumpPosition handles types 1 to 3 with the exact product n*p.
func jumpPosition[T Float](n, p T, kind QuantileType) (j, gamma T) {
	j0, hi, lo := floorProduct(n, p)
	whole := hi == 0 && lo == 0
	switch kind {
	case QuantileTypeType1:
		return j0, boolGamma[T](!whole, 0)
	case QuantileTypeType2:
		return j0, boolGamma[T](!whole, 0.5)
	}
	atHalf := hi == 0.5
	j = j0 - 1
	if hi > 0.5 || (atHalf && lo >= 0) {
		j = j0
	}
	even := floor(j*0.5) == j*0.5
	if atHalf && lo == 0 && even {
		return j, 0
	}
	return j, 1
}

func boolGamma[T Float](jump bool, whole T) T {
	if jump {
		return 1
	}
	return whole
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

// WeightedQuantile sorts data and weights together (by data, in place) and
// returns the inverted-CDF quantile: the first x whose cumulative weight reaches
// p*W, W=sum(weights). The unit is the data unit. InvalidInputError names "data",
// then "weights" (same length, finite, nonnegative, positive finite sum), then "p".
func WeightedQuantile[T Float](data []T, weights []T, p T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if _, err := checkWeights(data, weights); err != nil {
		return 0, err
	}
	if err := checkProbability("p", p); err != nil {
		return 0, err
	}
	for root := len(data)/2 - 1; root >= 0; root-- {
		siftPairs(data, weights, root, len(data))
	}
	for end := len(data) - 1; end >= 1; end-- {
		data[0], data[end] = data[end], data[0]
		weights[0], weights[end] = weights[end], weights[0]
		siftPairs(data, weights, 0, end)
	}
	return WeightedQuantileSorted(data, weights, p)
}

// WeightedQuantileSorted is WeightedQuantile for ascending data; nothing is
// changed. InvalidInputError names "data" (invalid or not sorted), then "weights",
// then "p".
func WeightedQuantileSorted[T Float](sorted []T, weights []T, p T) (T, error) {
	if _, err := checkData("data", sorted, 1); err != nil {
		return 0, err
	}
	if err := checkSorted("data", sorted); err != nil {
		return 0, err
	}
	total, err := checkWeights(sorted, weights)
	if err != nil {
		return 0, err
	}
	if err := checkProbability("p", p); err != nil {
		return 0, err
	}
	hi := T(p * total)
	lo := mulAdd(p, total, -hi)
	var cumulative sum[T]
	last := T(0)
	for i, x := range sorted {
		w := weights[i]
		cumulative.add(w)
		if w > 0 {
			last = x
			if c := cumulative.value(); c > hi || (c == hi && lo <= 0) {
				return x, nil
			}
		}
	}
	return last, nil
}

// WeightedMedian is WeightedQuantile at p=1/2; it sorts data and weights in place.
// Errors are those of WeightedQuantile.
func WeightedMedian[T Float](data []T, weights []T) (T, error) {
	return WeightedQuantile(data, weights, 0.5)
}

func checkWeights[T Float](data, weights []T) (T, error) {
	if len(weights) != len(data) {
		return 0, invalid("weights", "must match data and be finite and nonnegative")
	}
	var s sum[T]
	for _, w := range weights {
		if !isFinite(w) || w < 0 {
			return 0, invalid("weights", "must match data and be finite and nonnegative")
		}
		s.add(w)
	}
	total := s.value()
	if !isFinite(total) || total <= 0 {
		return 0, invalid("weights", "sum must be positive and finite")
	}
	return total, nil
}

// siftPairs restores the max-heap order (by data, total order) below root,
// moving the weights with the data.
func siftPairs[T Float](data, weights []T, root, end int) {
	for root < end/2 {
		child := 2*root + 1
		if child+1 < end && totalCmp(data[child], data[child+1]) < 0 {
			child++
		}
		if totalCmp(data[root], data[child]) >= 0 {
			break
		}
		data[root], data[child] = data[child], data[root]
		weights[root], weights[child] = weights[child], weights[root]
		root = child
	}
}
