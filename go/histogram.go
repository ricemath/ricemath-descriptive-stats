package stats

import "math"

// Bin rule: bin i of the edges e0 < ... < em is [e_i, e_i+1); the last bin is
// closed. A value on an inner edge goes to the bin on its right; a value outside
// [e0, em] is not counted. Sums, bin positions and exponentials run in float64
// and round once to T.

func histNum(n int) float64 {
	c, ok := countOf[float64](n)
	if !ok {
		return math.NaN()
	}
	return c
}

func checkEdges[T Float](edges []T) (int, error) {
	if _, err := checkData("edges", edges, 2); err != nil {
		return 0, err
	}
	for i := 1; i < len(edges); i++ {
		if !above(edges[i], edges[i-1]) {
			return 0, invalid("edges", "must increase strictly")
		}
	}
	return len(edges) - 1, nil
}

func checkEqual[T Float](lo, hi T, bins int) error {
	if !isFinite(lo) {
		return invalid("lo", "must be finite")
	}
	if !isFinite(hi) || hi <= lo || math.IsInf(float64(hi)-float64(lo), 0) {
		return invalid("hi", "must be finite and above lo")
	}
	if bins <= 0 || histNum(bins) != histNum(bins) {
		return invalid("bins", "must be at least 1")
	}
	return nil
}

func binOf(edge func(int) float64, bins int, x float64) (int, bool) {
	if x < edge(0) || x > edge(bins) {
		return 0, false
	}
	low, high := 0, bins
	for high-low > 1 {
		mid := low + (high-low)/2
		if edge(mid) <= x {
			low = mid
		} else {
			high = mid
		}
	}
	return low, true
}

func visit[T Float](data []T, edge func(int) float64, bins int, add func(bin, i int)) {
	for i, v := range data {
		if b, ok := binOf(edge, bins, float64(v)); ok {
			add(b, i)
		}
	}
}

func countInto[T Float](data []T, edge func(int) float64, bins int, counts []int) (int, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if err := checkLen("counts", len(counts), bins); err != nil {
		return 0, err
	}
	used := counts[:bins]
	clear(used)
	inside := 0
	visit(data, edge, bins, func(b, _ int) {
		used[b]++
		inside++
	})
	return inside, nil
}

func densityFromCounts[T Float](counts []int, inside int, edge func(int) float64, density []T) error {
	if inside == 0 {
		return noValue("no data value lies inside the edges")
	}
	total := histNum(inside)
	for i, c := range counts {
		density[i] = T(histNum(c) / (total * (edge(i+1) - edge(i))))
	}
	return nil
}

func edgeFunc[T Float](edges []T) func(int) float64 {
	return func(i int) float64 { return float64(edges[i]) }
}

func equalEdge(lo, hi float64, bins int) func(int) float64 {
	return func(i int) float64 {
		if i >= bins {
			return hi
		}
		return lo + (hi-lo)*histNum(i)/histNum(bins)
	}
}

// HistogramCounts counts the values of data in the bins of edges (strictly
// increasing, at least 2) into counts (at least one element per bin) and returns
// the number of values inside the edges. InvalidInputError names "data", "edges"
// or "counts".
func HistogramCounts[T Float](data, edges []T, counts []int) (int, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	bins, err := checkEdges(edges)
	if err != nil {
		return 0, err
	}
	return countInto(data, edgeFunc(edges), bins, counts)
}

// HistogramDensity writes the counts and the density (count per total inside
// per bin width, in 1/unit of data) of each bin. NoValueError means no value
// lies inside the edges.
func HistogramDensity[T Float](data, edges []T, counts []int, density []T) error {
	if _, err := checkData("data", data, 1); err != nil {
		return err
	}
	bins, err := checkEdges(edges)
	if err != nil {
		return err
	}
	if err := checkLen("counts", len(counts), bins); err != nil {
		return err
	}
	if err := checkLen("density", len(density), bins); err != nil {
		return err
	}
	edge := edgeFunc(edges)
	inside, err := countInto(data, edge, bins, counts)
	if err != nil {
		return err
	}
	return densityFromCounts(counts[:bins], inside, edge, density[:bins])
}

// HistogramEqualCounts is HistogramCounts for bins equal bins from lo to hi.
// InvalidInputError also names "lo", "hi" or "bins".
func HistogramEqualCounts[T Float](data []T, lo, hi T, bins int, counts []int) (int, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if err := checkEqual(lo, hi, bins); err != nil {
		return 0, err
	}
	return countInto(data, equalEdge(float64(lo), float64(hi), bins), bins, counts)
}

// HistogramEqualDensity is HistogramDensity for bins equal bins from lo to hi.
func HistogramEqualDensity[T Float](data []T, lo, hi T, bins int, counts []int, density []T) error {
	if _, err := checkData("data", data, 1); err != nil {
		return err
	}
	if err := checkEqual(lo, hi, bins); err != nil {
		return err
	}
	if err := checkLen("counts", len(counts), bins); err != nil {
		return err
	}
	if err := checkLen("density", len(density), bins); err != nil {
		return err
	}
	edge := equalEdge(float64(lo), float64(hi), bins)
	inside, err := countInto(data, edge, bins, counts)
	if err != nil {
		return err
	}
	return densityFromCounts(counts[:bins], inside, edge, density[:bins])
}

func histWeights[T Float](data, weights []T) error {
	if _, err := checkData("weights", weights, 1); err != nil {
		return err
	}
	if len(weights) != len(data) {
		return invalid("weights", "must have the length of data")
	}
	for _, w := range weights {
		if w < 0 {
			return invalid("weights", "must not be negative")
		}
	}
	return nil
}

func weighInto[T Float](data, weights []T, edge func(int) float64, bins int, sums []T) float64 {
	used := sums[:bins]
	clear(used)
	total := 0.0
	visit(data, edge, bins, func(b, i int) {
		used[b] += weights[i]
		total += float64(weights[i])
	})
	return total
}

// HistogramWeighted writes the weight sum of each bin into sums (at least one
// element per bin) and returns the total weight inside the edges.
// InvalidInputError also names "weights" or "sums".
func HistogramWeighted[T Float](data, weights, edges, sums []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	if err := histWeights(data, weights); err != nil {
		return 0, err
	}
	bins, err := checkEdges(edges)
	if err != nil {
		return 0, err
	}
	if err := checkLen("sums", len(sums), bins); err != nil {
		return 0, err
	}
	return finiteValue(T(weighInto(data, weights, edgeFunc(edges), bins, sums)))
}

// HistogramWeightedDensity writes weight per total weight inside per bin width.
// NoValueError means the weight inside the edges is 0.
func HistogramWeightedDensity[T Float](data, weights, edges, density []T) error {
	if _, err := checkData("data", data, 1); err != nil {
		return err
	}
	if err := histWeights(data, weights); err != nil {
		return err
	}
	bins, err := checkEdges(edges)
	if err != nil {
		return err
	}
	if err := checkLen("density", len(density), bins); err != nil {
		return err
	}
	edge := edgeFunc(edges)
	used := density[:bins]
	total := weighInto(data, weights, edge, bins, used)
	if total <= 0 || math.IsInf(total, 0) || math.IsNaN(total) {
		return noValue("the weight inside the edges is not positive")
	}
	for i := range used {
		used[i] = T(float64(used[i]) / (total * (edge(i+1) - edge(i))))
	}
	return nil
}

// histStd returns the standard deviation (divisor n-1) and n in float64.
func histStd[T Float](data []T) (s, n float64, err error) {
	if _, err = checkData("data", data, 2); err != nil {
		return 0, 0, err
	}
	lo, hi, total := math.Inf(1), math.Inf(-1), 0.0
	for _, v := range data {
		x := float64(v)
		lo, hi, total = math.Min(lo, x), math.Max(hi, x), total+x
	}
	if lo >= hi {
		return 0, 0, noValue("the data are constant")
	}
	n = histNum(len(data))
	m0 := total / n
	dev := 0.0
	for _, v := range data {
		dev += float64(v) - m0
	}
	m := m0 + dev/n
	ss := 0.0
	for _, v := range data {
		ss += (float64(v) - m) * (float64(v) - m)
	}
	return math.Sqrt(ss / (n - 1)), n, nil
}

// BinWidthSturges returns (max - min) / (ceil(log2 n) + 1), in data units.
func BinWidthSturges[T Float](data []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	lo, hi := math.Inf(1), math.Inf(-1)
	for _, v := range data {
		lo, hi = math.Min(lo, float64(v)), math.Max(hi, float64(v))
	}
	if hi <= lo {
		return 0, noValue("the data are constant")
	}
	k := 1.0
	for p := 1; p < len(data); p *= 2 {
		k++
	}
	return finiteValue(T((hi - lo) / k))
}

// BinWidthScott returns (24 sqrt(pi))^(1/3) s n^(-1/3), in data units.
func BinWidthScott[T Float](data []T) (T, error) {
	s, n, err := histStd(data)
	if err != nil {
		return 0, err
	}
	c := math.Cbrt(24 * math.Sqrt(math.Pi))
	return finiteValue(T(c * s / math.Cbrt(n)))
}

// BinWidthFreedmanDiaconis returns 2 IQR n^(-1/3) (IQR of type 7), in data
// units. It sorts data in place. NoValueError means the IQR is 0.
func BinWidthFreedmanDiaconis[T Float](data []T) (T, error) {
	n, err := checkData("data", data, 2)
	if err != nil {
		return 0, err
	}
	q, err := Iqr(data, QuantileTypeType7)
	if err != nil {
		return 0, err
	}
	if float64(q) <= 0 {
		return 0, noValue("the interquartile range is 0")
	}
	return finiteValue(T(2 * float64(q) / math.Cbrt(float64(n))))
}

// BandwidthScott returns s n^(-1/5), in data units.
func BandwidthScott[T Float](data []T) (T, error) {
	s, n, err := histStd(data)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(s * math.Pow(n, -0.2)))
}

// BandwidthSilverman returns (4/3)^(1/5) s n^(-1/5), in data units.
func BandwidthSilverman[T Float](data []T) (T, error) {
	s, n, err := histStd(data)
	if err != nil {
		return 0, err
	}
	return finiteValue(T(math.Pow(4.0/3.0, 0.2) * s * math.Pow(n, -0.2)))
}

func checkKDE[T Float](data []T, bandwidth, at T) (float64, error) {
	n, err := checkData("data", data, 1)
	if err != nil {
		return 0, err
	}
	if !isFinite(bandwidth) || !above(bandwidth, 0) {
		return 0, invalid("bandwidth", "must be finite and above 0")
	}
	if !isFinite(at) {
		return 0, invalid("at", "must be finite")
	}
	return float64(n), nil
}

// KDEGaussian returns the Gaussian kernel density estimate at at, in 1/unit of data.
func KDEGaussian[T Float](data []T, bandwidth, at T) (T, error) {
	n, err := checkKDE(data, bandwidth, at)
	if err != nil {
		return 0, err
	}
	h, a, total := float64(bandwidth), float64(at), 0.0
	for _, v := range data {
		z := (a - float64(v)) / h
		total += math.Exp(-0.5 * z * z)
	}
	return finiteValue(T(total / (n * h * math.Sqrt(2*math.Pi))))
}

// KDEGaussianCDF returns the cumulative distribution of the Gaussian kernel
// density estimate at at (0 to 1).
func KDEGaussianCDF[T Float](data []T, bandwidth, at T) (T, error) {
	n, err := checkKDE(data, bandwidth, at)
	if err != nil {
		return 0, err
	}
	h, a, total := float64(bandwidth), float64(at), 0.0
	for _, v := range data {
		total += 0.5 * math.Erfc(-(a-float64(v))/h/math.Sqrt2)
	}
	return finiteValue(T(min(max(total/n, 0), 1)))
}
