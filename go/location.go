package stats

// TrimmedMean sorts data in place and returns the mean after removing
// k=floor(n*proportion) values from each end; k is exact for the binary value of
// proportion. Formula: mean of x(k+1)..x(n-k); the unit is the data unit.
// InvalidInputError names "data" (empty, nonfinite, inexact length), then
// "proportion" (finite, at least 0, below 1/2). NoValueError means a nonfinite result.
func TrimmedMean[T Float](data []T, proportion T) (T, error) {
	n, err := checkData("data", data, 1)
	if err != nil {
		return 0, err
	}
	if err := checkProportion("proportion", proportion); err != nil {
		return 0, err
	}
	data = sortedCopyless(data)
	k, _, _ := floorProduct(n, proportion)
	cut := int(k)
	inner := data[cut : len(data)-cut]
	return finiteValue(locationMean(0, inner[0], inner, inner[0], n-2*k))
}

// WinsorizedMean sorts data in place and returns the mean in which the
// k=floor(n*proportion) values at each end are replaced by the nearest retained
// value. Formula: (k*x(k+1) + sum x(k+1)..x(n-k) + k*x(n-k))/n; the unit is the data
// unit. Errors are those of TrimmedMean.
func WinsorizedMean[T Float](data []T, proportion T) (T, error) {
	n, err := checkData("data", data, 1)
	if err != nil {
		return 0, err
	}
	if err := checkProportion("proportion", proportion); err != nil {
		return 0, err
	}
	data = sortedCopyless(data)
	k, _, _ := floorProduct(n, proportion)
	cut := int(k)
	inner := data[cut : len(data)-cut]
	return finiteValue(locationMean(cut, inner[0], inner, inner[len(inner)-1], n))
}

func sortedCopyless[T Float](data []T) []T {
	_ = SortValues(data) // data was checked: SortValues cannot fail
	return data
}

// HodgesLehmann returns the median of the n(n+1)/2 Walsh averages (x_i+x_j)/2,
// i<=j, in data units, using overflow-safe midpoints. It writes and sorts the first
// n(n+1)/2 elements of scratch; data is unchanged. InvalidInputError names "data"
// (invalid, or a Walsh count that overflows), then "scratch" (too short).
func HodgesLehmann[T Float](data []T, scratch []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	n := len(data)
	need := n / 2 * (n + 1)
	if n%2 == 1 {
		need = n * ((n + 1) / 2)
	}
	if n > 0 && need/n < (n+1)/2 {
		return 0, invalid("data", "Walsh count overflows")
	}
	if err := checkLen("scratch", len(scratch), need); err != nil {
		return 0, err
	}
	work := scratch[:need]
	at := 0
	for i, x := range data {
		for _, y := range data[i:] {
			work[at] = midpoint(x, y)
			at++
		}
	}
	return Median(work)
}

// HodgesLehmannShift returns the median of all differences x[i]-y[j] in data
// units; it is positive when x lies above y. It writes and sorts the first
// len(x)*len(y) elements of scratch; x and y are unchanged. InvalidInputError names
// "x" or "y" (invalid, or a difference count that overflows or is inexact in T),
// then "scratch" (too short). NoValueError means an overflowing difference.
func HodgesLehmannShift[T Float](x []T, y []T, scratch []T) (T, error) {
	if _, err := checkData("x", x, 1); err != nil {
		return 0, err
	}
	if _, err := checkData("y", y, 1); err != nil {
		return 0, err
	}
	need := len(x) * len(y)
	if need/len(y) != len(x) {
		return 0, invalid("x", "difference count overflows")
	}
	if _, ok := countOf[T](need); !ok {
		return 0, invalid("x", "difference count is not exact in this type")
	}
	if err := checkLen("scratch", len(scratch), need); err != nil {
		return 0, err
	}
	work := scratch[:need]
	at := 0
	for _, a := range x {
		for _, b := range y {
			d := T(a - b)
			if !isFinite(d) {
				return 0, noValue("difference above the type range")
			}
			work[at] = d
			at++
		}
	}
	return Median(work)
}

// locationMean is a corrected two-pass mean, in units of the largest magnitude,
// of lower (cut times), inner, and upper (cut times); n is the value count.
func locationMean[T Float](cut int, lower T, inner []T, upper T, n T) T {
	each := func(f func(T)) {
		for range cut {
			f(lower)
		}
		for _, v := range inner {
			f(v)
		}
		for range cut {
			f(upper)
		}
	}
	var scale T
	each(func(x T) { scale = fmax(scale, abs(x)) })
	if scale <= 0 {
		return 0
	}
	var total, correction sum[T]
	each(func(x T) { total.add(T(x / scale)) })
	mean := T(total.value() / n)
	each(func(x T) { correction.add(T(x/scale) - mean) })
	return T(mean+T(correction.value()/n)) * scale
}
