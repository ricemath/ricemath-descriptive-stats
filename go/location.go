package stats

// TrimmedMean sorts data in place and returns the mean of x(k+1)..x(n-k), where
// k=floor(n*proportion) is exact for the binary proportion; unit of data.
// InvalidInputError names "data" (empty, nonfinite), then "proportion" (0 to below
// 1/2). NoValueError means a nonfinite result.
func TrimmedMean[T Float](data []T, proportion T) (T, error) {
	return trimWin(data, proportion, false)
}

// WinsorizedMean sorts data in place and returns (k*x(k+1) + sum x(k+1)..x(n-k) +
// k*x(n-k))/n, k=floor(n*proportion); unit of data. Errors as TrimmedMean.
func WinsorizedMean[T Float](data []T, proportion T) (T, error) {
	return trimWin(data, proportion, true)
}

func trimWin[T Float](data []T, proportion T, winsor bool) (T, error) {
	n, err := checkData("data", data, 1)
	if err != nil {
		return 0, err
	}
	if err := checkProportion("proportion", proportion); err != nil {
		return 0, err
	}
	_ = SortValues(data) // data was checked: SortValues cannot fail
	k, _, _ := floorProduct(n, proportion)
	cut := int(k)
	inner := data[cut : len(data)-cut]
	if winsor {
		return finiteValue(locationMean(cut, inner[0], inner, inner[len(inner)-1], n))
	}
	return finiteValue(locationMean(0, inner[0], inner, inner[0], n-2*k))
}

// HodgesLehmann returns the median of the Walsh averages (x_i+x_j)/2, i<=j, in
// data units. It overwrites the first n(n+1)/2 elements of scratch. InvalidInputError
// names "data" (invalid, or a count that overflows), then "scratch" (too short).
func HodgesLehmann[T Float](data []T, scratch []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	n := len(data)
	need := n * ((n + 1) / 2)
	if n%2 == 0 {
		need = n / 2 * (n + 1)
	}
	if need/n < (n+1)/2 {
		return 0, invalid("data", "Walsh count overflows")
	}
	if err := checkLen("scratch", len(scratch), need); err != nil {
		return 0, err
	}
	work := scratch[:0]
	for i, x := range data {
		for _, y := range data[i:] {
			work = append(work, midpoint(x, y))
		}
	}
	return Median(work)
}

// HodgesLehmannShift returns the median of all x[i]-y[j], in data units; positive
// when x lies above y. It overwrites the first len(x)*len(y) elements of scratch.
// InvalidInputError names "x" or "y" (invalid, or a count that overflows or is
// inexact in T), then "scratch". NoValueError means an overflowing difference.
func HodgesLehmannShift[T Float](x []T, y []T, scratch []T) (T, error) {
	if _, err := checkData("x", x, 1); err != nil {
		return 0, err
	}
	if _, err := checkData("y", y, 1); err != nil {
		return 0, err
	}
	need := len(x) * len(y)
	if _, ok := countOf[T](need); need/len(y) != len(x) || !ok {
		return 0, invalid("x", "difference count overflows or is inexact")
	}
	if err := checkLen("scratch", len(scratch), need); err != nil {
		return 0, err
	}
	work := scratch[:0]
	for _, a := range x {
		for _, b := range y {
			d := T(a - b)
			if !isFinite(d) {
				return 0, noValue("difference above the type range")
			}
			work = append(work, d)
		}
	}
	return Median(work)
}

// locationMean is a corrected two-pass mean, in units of the largest magnitude,
// of lower (cut times), inner and upper (cut times); n is the value count.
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
