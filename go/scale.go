package stats

import "math"

// Mad returns median |x_i-median(x)| in data units, sorting data in place.
// InvalidInputError checks data (nonempty, finite, exactly countable), then
// scratch (at least len(data)). NoValueError means a nonfinite result.
func Mad[T Float](data []T, scratch []T) (T, error) {
	if _, err := checkData("data", data, 1); err != nil {
		return 0, err
	}
	n := len(data)
	if err := checkLen("scratch", len(scratch), n); err != nil {
		return 0, err
	}
	center, _ := Median(data) // Data was validated above.
	largest := fromF64[T](math.MaxFloat64)
	if is32[T]() {
		largest = fromF64[T](math.MaxFloat32)
	}
	for i, x := range data {
		scratch[i] = min(abs(T(x-center)), largest)
	}
	v, _ := Median(scratch[:n]) // Distances were saturated to finite values.
	return finiteValue(v)
}

// MadNormal returns Mad * MadNormalConstant in data units, sorting data.
// InvalidInputError checks data then scratch as Mad; NoValueError means overflow.
func MadNormal[T Float](data []T, scratch []T) (T, error) {
	v, err := Mad(data, scratch)
	if err != nil {
		return 0, err
	}
	return finiteValue(v * T(MadNormalConstant))
}

// Sn returns SnNormalConstant * lomed_i himed_j |x_i-x_j| in data units,
// including j=i, without small-sample correction or changing data.
// InvalidInputError checks data (two finite countable values, representable 2*n),
// then scratch (2*n slots); NoValueError means overflow.
func Sn[T Float](data []T, scratch []T) (T, error) {
	if _, err := checkData("data", data, 2); err != nil {
		return 0, err
	}
	n := len(data)
	if n > int(^uint(0)>>1)/2 {
		return 0, invalid("data", "scratch length overflows")
	}
	if err := checkLen("scratch", len(scratch), 2*n); err != nil {
		return 0, err
	}
	distances, medians := scratch[:n], scratch[n:2*n]
	for i, x := range data {
		for j, y := range data {
			distances[j] = abs(T(x - y))
		}
		medians[i] = scaleSelect(distances, n/2)
	}
	return finiteValue(scaleSelect(medians, (n-1)/2) * T(SnNormalConstant))
}

// Qn returns QnNormalConstant times the k-th |x_i-x_j|, i<j, in data units:
// h=floor(n/2)+1, k=h*(h-1)/2; no small-sample correction. Data is unchanged.
// InvalidInputError checks data (two finite countable values, representable pair
// count), then scratch (n*(n-1)/2 slots); NoValueError means overflow.
func Qn[T Float](data []T, scratch []T) (T, error) {
	if _, err := checkData("data", data, 2); err != nil {
		return 0, err
	}
	need, err := scalePairCount(len(data))
	if err != nil {
		return 0, err
	}
	if err = checkLen("scratch", len(scratch), need); err != nil {
		return 0, err
	}
	distances := scratch[:need]
	k := 0
	for i, x := range data {
		for _, y := range data[i+1:] {
			distances[k] = abs(T(x - y))
			k++
		}
	}
	rank, _ := scalePairCount(len(data)/2 + 1) // No larger than the checked pair count.
	return finiteValue(scaleSelect(distances, rank-1) * T(QnNormalConstant))
}

func scalePairCount(n int) (int, error) {
	a, b := n, (n-1)/2
	if n%2 == 0 {
		a, b = n/2, n-1
	}
	if b != 0 && a > int(^uint(0)>>1)/b {
		return 0, invalid("data", "pair count overflows")
	}
	return a * b, nil
}

// scaleSelect partitions in place around a pivot, keeping equal distances together.
func scaleSelect[T Float](data []T, k int) T {
	for len(data) > 1 {
		pivot := data[len(data)/2]
		lo, i, hi := 0, 0, len(data)
		for i < hi {
			switch totalCmp(data[i], pivot) {
			case -1:
				data[lo], data[i] = data[i], data[lo]
				lo++
				i++
			case 1:
				hi--
				data[i], data[hi] = data[hi], data[i]
			default:
				i++
			}
		}
		switch {
		case k < lo:
			data = data[:lo]
		case k >= hi:
			data = data[hi:]
			k -= hi
		default:
			return pivot
		}
	}
	return data[0]
}

// Normal consistency constants copied mechanically from src/generated/consts.rs.
const (
	// MadNormalConstant is the generated asymptotic normal consistency factor.
	MadNormalConstant = 1.482_602_218_505_601_8
	// SnNormalConstant is the generated asymptotic normal consistency factor.
	SnNormalConstant = 1.192_598_553_123_208_4
	// QnNormalConstant is the generated asymptotic normal consistency factor.
	QnNormalConstant = 2.219_144_465_985_076
)
